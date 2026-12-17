"""Audit the existing STKCraft GitHub hooks without exposing their secrets.

Requires authenticated GitHub CLI access with repository hook read permission.
An explicit --ping sends a signed GitHub ping; it does not queue deployment.
"""
from __future__ import annotations
import argparse
from datetime import datetime, timezone
import json
from pathlib import Path
import subprocess
import time

REPOSITORIES=('spacelibres/STKCraft-time','spacelibres/STKCraft-Geocalc')
ENDPOINT='https://www.stkcraft.com/webhook'

def inspect_hook(hook: dict, deliveries: list[dict]) -> dict:
    config=hook.get('config',{})
    failures=[]
    if not hook.get('active'): failures.append('Hook is inactive')
    if config.get('url')!=ENDPOINT: failures.append('Unexpected receiver URL')
    if str(config.get('insecure_ssl'))!='0': failures.append('TLS verification is disabled')
    if config.get('content_type')!='json': failures.append('JSON delivery is required')
    if set(hook.get('events',[]))!={'push'}: failures.append('Expected only the push event')
    latest=deliveries[0] if deliveries else None
    if latest is None: failures.append('No recent delivery evidence')
    elif not 200<=int(latest.get('status_code') or 0)<300: failures.append('Latest delivery did not succeed')
    return {'hook_id':hook.get('id'),'active':bool(hook.get('active')),
            'expected_endpoint':ENDPOINT,'events':hook.get('events',[]),
            'latest_delivery':None if latest is None else {
                'id':str(latest.get('id')),'event':latest.get('event'),
                'status_code':latest.get('status_code'),'delivered_at':latest.get('delivered_at')},
            'failures':failures}

def api(path: str, method: str='GET'):
    result=subprocess.run(['gh','api','--method',method,path],capture_output=True,text=True,encoding='utf-8')
    if result.returncode: raise RuntimeError('GitHub hook API request failed; check authentication and hook permissions')
    return json.loads(result.stdout) if result.stdout.strip() else None

def main() -> int:
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ping',action='store_true')
    parser.add_argument('--out',type=Path)
    args=parser.parse_args()
    report={'checked_at':datetime.now(timezone.utc).isoformat(),'repositories':[]}
    for repository in REPOSITORIES:
        hooks=api(f'repos/{repository}/hooks')
        relevant=[hook for hook in hooks if hook.get('config',{}).get('url')==ENDPOINT]
        if len(relevant)!=1:
            report['repositories'].append({'repository':repository,'failures':['Expected exactly one managed receiver hook']})
            continue
        hook=relevant[0];path=f'repos/{repository}/hooks/{hook["id"]}'
        previous=api(path+'/deliveries?per_page=10')
        deliveries=previous
        if args.ping:
            old={row['id'] for row in previous}
            api(path+'/pings','POST')
            for _ in range(20):
                deliveries=api(path+'/deliveries?per_page=10')
                if any(row['id'] not in old and row.get('event')=='ping' for row in deliveries): break
                time.sleep(1)
        row=inspect_hook(hook,deliveries);row['repository']=repository
        if args.ping and not any(d['id'] not in old and d.get('event')=='ping' and d.get('status_code')==200 for d in deliveries):
            row['failures'].append('A new successful ping was not observed')
        report['repositories'].append(row)
    report['healthy']=all(not row['failures'] for row in report['repositories'])
    output=json.dumps(report,indent=2)+'\n'
    if args.out:
        args.out.parent.mkdir(parents=True,exist_ok=True);args.out.write_text(output,encoding='utf-8')
    print(output,end='')
    return 0 if report['healthy'] else 1

if __name__=='__main__':
    raise SystemExit(main())
