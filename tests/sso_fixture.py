"""PadHub contract checks, using PadDrive's real callback, API and SFTP fixture."""
import base64
import hashlib
import json
import secrets
import signal
import subprocess
import threading
import time
import urllib.parse
from http.server import BaseHTTPRequestHandler, HTTPServer


def verify_sso(command, env, log, wait_ready, request, check):
    secret = secrets.token_urlsafe(32)
    handle = secrets.token_urlsafe(32)
    code = secrets.token_urlsafe(32)
    replies = []
    calls = []

    class Hub(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_POST(self):
            assert self.headers.get('Authorization') == 'Bearer ' + secret
            body = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
            assert body.pop('client') == 'drive'
            calls.append(self.path)
            identity = {'user': {'id': '123', 'login': 'alice'}, 'expiresAt': (int(time.time()) + 600) * 1000}
            if self.path == '/api/sso/exchange':
                assert body['code'] == code
                digest = hashlib.sha256(body['code_verifier'].encode()).digest()
                assert base64.urlsafe_b64encode(digest).decode().rstrip('=') == challenge
                identity['handle'] = handle
            else:
                assert body == {'handle': handle}
            status = replies.pop(0) if replies else 200
            self.send_response(status)
            if status == 307:
                self.send_header('Location', '/unexpected-redirect')
            self.end_headers()
            if status == 200:
                self.wfile.write(json.dumps(identity).encode())

    def begin(prompt):
        _, headers = request('GET', '/api/auth/github?prompt=' + prompt, expected=303)
        url = urllib.parse.urlsplit(headers['location'])
        assert url.netloc == 'hub.example.org' and url.path == '/api/sso/authorize'
        query = urllib.parse.parse_qs(url.query)
        assert query['client'] == ['drive'] and query['prompt'] == [prompt]
        assert secret not in headers['location'] and 'code_verifier' not in query
        state = query['state'][0]
        cookie = headers['set-cookie'].split(';')[0]
        assert cookie == 'paddrive-oauth=' + state
        return '/api/auth/callback?state=' + state, {'Cookie': cookie}, query['code_challenge'][0]

    with HTTPServer(('127.0.0.1', 0), Hub) as hub:
        thread = threading.Thread(target=hub.serve_forever, daemon=True)
        thread.start()
        config = env | {'PAD_SSO_URL': 'https://hub.example.org', 'PAD_SSO_SECRET': secret,
                        'PAD_SSO_INTERNAL_URL': f'http://127.0.0.1:{hub.server_port}'}
        for name in ['GITHUB_CLIENT_ID', 'GITHUB_CLIENT_SECRET', 'PAD_TEST_SESSION']:
            config.pop(name, None)
        proc = subprocess.Popen(command, env=config, stdout=log, stderr=log)
        try:
            wait_ready(proc)
            _, headers = request('GET', '/api/auth/me', expected=401)
            assert headers['x-pad-sso'] == '1'
            path, login, _ = begin('none')
            _, headers = request('GET', path + '&error=login_required', headers=login, expected=303)
            check('SSO silent fallback without GitHub credentials', headers['location'] == '/?auth=login_required')
            path, login, challenge = begin('login')
            _, headers = request('GET', path + 'wrong&code=' + code, headers=login, expected=303)
            check('SSO rejects wrong state before contacting PadHub', headers['location'] == '/?auth=denied' and not calls)
            _, headers = request('GET', path + '&code=' + code, headers=login, expected=303)
            assert headers['location'] == '/?auth=connected'
            cookie = headers['set-cookie'].split(';')[0]
            assert cookie.startswith('paddrive-session=') and handle not in cookie
            _, replay = request('GET', path + '&code=' + code, headers=login, expected=303)
            check('SSO PKCE exchange and one-time state', replay['location'] == '/?auth=denied' and calls == ['/api/sso/exchange'])
            session = {'Cookie': cookie}
            me, _ = request('GET', '/api/auth/me', headers=session)
            request('GET', '/api/v1/files?path=/', headers=session)
            check('SSO checks every request without disclosing the handle', me == {'id': '123', 'login': 'alice'} and calls[-2:] == ['/api/sso/check'] * 2)
            replies.extend([307, 503, 204])
            request('GET', '/api/v1/files?path=/', headers=session, expected=503)
            request('POST', '/api/auth/logout', headers=session, expected=503)
            request('POST', '/api/auth/logout', headers=session, expected=204)
            request('GET', '/api/auth/me', headers=session, expected=401)
            check('SSO refuses redirects and retries global logout after outage', calls[-3:] == ['/api/sso/check', '/api/sso/logout', '/api/sso/logout'])
            path, login, challenge = begin('none')
            _, headers = request('GET', path + '&code=' + code, headers=login, expected=303)
            session = {'Cookie': headers['set-cookie'].split(';')[0]}
            replies.append(401)
            request('GET', '/api/v1/files?path=/', headers=session, expected=401)
            request('GET', '/api/auth/me', headers=session, expected=401)
            check('SSO revocation invalidates the local session', calls[-2:] == ['/api/sso/exchange', '/api/sso/check'])
        finally:
            if proc.poll() is None:
                proc.send_signal(signal.SIGINT)
                proc.wait(timeout=15)
            hub.shutdown()
            thread.join()
