import importlib.util
from pathlib import Path
import unittest

spec=importlib.util.spec_from_file_location('github_webhooks',Path(__file__).resolve().parents[1]/'github_webhooks.py')
module=importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class WebhookAudit(unittest.TestCase):
    def hook(self):
        return {'id':123,'active':True,'events':['push'],'config':{'url':'https://www.stkcraft.com/webhook','content_type':'json','insecure_ssl':'0','secret':'never-print-this'}}
    def test_expected_hook_is_valid_and_secret_is_not_serialized(self):
        report=module.inspect_hook(self.hook(),[{'id':42,'event':'ping','status_code':200}])
        self.assertEqual(report['failures'],[])
        self.assertNotIn('never-print-this',str(report))
    def test_insecure_wrong_or_inactive_hooks_fail(self):
        for change in ('url','insecure_ssl','active','content_type'):
            hook=self.hook()
            if change=='active':hook['active']=False
            else:hook['config'][change]={'url':'http://other.invalid/webhook','insecure_ssl':'1','content_type':'form'}[change]
            self.assertTrue(module.inspect_hook(hook,[])['failures'])
    def test_no_delivery_and_failed_latest_delivery_are_not_healthy(self):
        self.assertTrue(module.inspect_hook(self.hook(),[])['failures'])
        self.assertTrue(module.inspect_hook(self.hook(),[{'id':42,'event':'push','status_code':500}])['failures'])
    def test_large_delivery_ids_remain_exact(self):
        report=module.inspect_hook(self.hook(),[{'id':3860060000281952001,'event':'push','status_code':202}])
        self.assertEqual(report['latest_delivery']['id'],'3860060000281952001')
