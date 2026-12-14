#!/usr/bin/env python3
"""Runtime checks against the unmodified SolidCraft 0.42.0 native plugin host."""
from __future__ import annotations
import json,os,pathlib,subprocess,sys,math
ROOT=pathlib.Path(__file__).resolve().parent
CLI=os.environ.get('SOLIDCRAFT_CLI','solidcraft-cli')
PACKAGE=pathlib.Path(sys.argv[1] if len(sys.argv)>1 else '/workspace/work/printable-threads-v02/dist/solidcraft-printable-threads').resolve()
ZIP=pathlib.Path(sys.argv[2] if len(sys.argv)>2 else '/workspace/work/printable-threads-v02/dist/solidcraft-printable-threads-0.2.0.zip').resolve()
ENV={**os.environ,'XDG_DATA_HOME':str(ROOT/'data'),'XDG_CONFIG_HOME':str(ROOT/'config')}
(ROOT/'results').mkdir(exist_ok=True);(ROOT/'data'/'solidcraft'/'plugins').mkdir(parents=True,exist_ok=True);SUMMARY=[]
class Client:
 def __init__(self,name):
  self.name=name;self.i=0;self.log=[];self.err=open(ROOT/'results'/f'{name}-stderr.log','w')
  self.p=subprocess.Popen([str(CLI),'mcp','--headless','--allow-path',str(ROOT),'--allow-path',str(PACKAGE.parent)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=self.err,env=ENV,text=True)
  self.rpc('initialize',{'protocolVersion':'2024-11-05','capabilities':{},'clientInfo':{'name':'printable-threads-v02-tests','version':'0.2.0'}})
 def rpc(self,method,params):
  self.i+=1;q={'jsonrpc':'2.0','id':self.i,'method':method,'params':params};self.p.stdin.write(json.dumps(q)+'\n');self.p.stdin.flush()
  while True:
   line=self.p.stdout.readline()
   if not line:raise RuntimeError('Host ended')
   r=json.loads(line)
   if r.get('id')==self.i:break
  self.log.append({'request':q,'response':r});self.flush()
  if 'error' in r:raise RuntimeError(str(r['error']))
  return r['result']
 def execute(self,command_id,**params):
  r=self.rpc('tools/call',{'name':'execute','arguments':{'command':command_id,'params':params,'verbose':True}})
  txt='\n'.join(x['text'] for x in r.get('content',[]) if x.get('type')=='text')
  if r.get('isError'):raise RuntimeError(txt)
  return json.loads(txt)
 def state(self):return self.execute('document.inspect',measure=False,sketch_counts=False)
 def measure(self):return self.execute('inspect.measure')
 def flush(self):(ROOT/'results'/f'{self.name}-rpc.json').write_text(json.dumps(self.log,indent=2)+'\n')
 def close(self):self.flush();self.p.terminate();self.p.wait(timeout=10);self.err.close()
def check(b,m):
 if not b:raise AssertionError(m)
def record(name,**kw):
 SUMMARY.append({'test':name,'passed':True,**kw});(ROOT/'results'/'summary.json').write_text(json.dumps(SUMMARY,indent=2)+'\n');print('PASS',name,kw,flush=True)
def step(c,**p):return c,p
def recipe(d=60,length=20,internal=True,axis='Z'):
 if internal:
  cmds=[step('solid.cylinder',radius=d/2+max(d/6,4),height=length,axis=axis,body_name='Part'),step('solid.cylinder',radius=d/2,height=length,axis=axis,operation='cut',targets=['Part'])]
 else:cmds=[step('solid.cylinder',radius=d/2,height=length,axis=axis,body_name='Part')]
 pick=[d/2,0,length-.2*length] if axis=='Z' else [length-.2*length,d/2,0]
 return cmds,[('Part',pick)]
def setup(c,cmds,picks):
 for command,p in cmds:c.execute(command,**p)
 c.execute('select.set',items=[{'type':'face','body':body,'point':point} for body,point in picks])
 return c.execute('selection.get',detail=True)
def inspect(c):return c.execute('plugin.inspect',path=str(PACKAGE))['approval']
def execute_case(name,cmds,picks,params=None,entry='internal',expected_d=None,expected_p=None,expected_count=None,normalizes=None,expect_error=None,lead=False):
 c=Client(name)
 try:
  selected=setup(c,cmds,picks);before=c.state();volume=c.measure()['total']['volume_mm3'];approval=inspect(c)
  try:r=c.execute('plugin.run',path=str(PACKAGE),approval=approval,entry=entry,params=params or {})['result']
  except RuntimeError as e:
   if expect_error is None:raise
   check(expect_error in str(e),'unexpected error '+str(e));after=c.state();v=c.measure()['total']['volume_mm3']
   check(before['timeline']==after['timeline'] and before['undo']==after['undo'] and abs(v-volume)<1e-6,'error failed rollback')
   record(name,error=str(e),rollback=True);return
  check(expect_error is None,'expected refusal but succeeded')
  after=c.state();measure=c.measure();v=measure['total']['volume_mm3'];check(after['undo']==before['undo']+1,'one undo');check(all(b['closed'] for b in measure['bodies']),'closed solids');check(all(not f.get('error') for f in after['timeline']),'healthy timeline')
  check(r['count']==(len(picks) if expected_count is None else expected_count),'thread count')
  threads=[]
  for t in r['threads']:
   if expected_d is not None:check(abs(t['nominal_diameter_mm']-expected_d)<1e-7,'nominal diameter')
   if expected_p is not None:check(abs(t['pitch_mm']-expected_p)<1e-7,'pitch')
   if normalizes is not None:check(t['blank_prepared']==normalizes,'blank normalization')
   check(t['lead_in']==lead,'lead in')
   native=c.execute('timeline.inspect',feature=t['native_thread_feature']);check(native['definition']['modeled'] is True,'modeled native feature')
   check(native['definition']['designation']==t['effective_designation'],'native designation')
   tinfo=t['resolved_thread'];check(abs(t['actual_length_mm']-(tinfo['end']-tinfo['start']))<1e-8,'reported exact extent')
   threads.append({k:t[k] for k in ['body','effective_designation','actual_length_mm','blank_prepared','lead_in','lead_depth_mm']})
  check(c.execute('selection.get',detail=True)['count']==0,'selection cleared')
  c.execute('edit.undo');check(abs(c.measure()['total']['volume_mm3']-volume)<1e-6,'undo restores exact volume')
  c.execute('edit.redo');check(abs(c.measure()['total']['volume_mm3']-v)<1e-6,'redo restores exact volume')
  c.execute('file.save_as',path=str(ROOT/'results'/f'{name}.sc'),cache=False)
  record(name,threads=threads,undo_steps=1,volume_before=volume,volume_after=v)
 finally:c.close()
def main():
 global PACKAGE
 c=Client('install')
 try:
  dry=c.execute('plugin.install',path=str(ZIP),dry_run=True);check(dry['version']=='0.2.0','version')
  installed=c.execute('plugin.install',path=str(ZIP),replace=True);PACKAGE=pathlib.Path(installed['folder']);check(installed['installed'],'installed')
  for entry in installed['entries']:check(c.execute('engine.describe',command=entry)['input'] is not None,'schema')
  record('install_and_schema',entries=installed['entries'],approval=inspect(c))
 finally:c.close()
 for d,p in [(6,1),(12,1.75),(60,3)]:
  cmds,picks=recipe(d);execute_case(f'internal_M{d}',cmds,picks,{'diameter':str(d),'pitch':str(p),'length':'20','clearance':'0.35'},expected_d=d,expected_p=p,normalizes=d<60)
 cmds,picks=recipe(14.4,8.8);execute_case('custom_M14_4x2_2',cmds,picks,{'diameter':'14.4','pitch':'2.2','length':'8.8','clearance':'0.15'},expected_d=14.4,expected_p=2.2)
 cmds,picks=recipe();execute_case('auto_M60_coarse',cmds,picks,{'diameter':'auto','pitch':'auto','length':'auto','clearance':'auto'},expected_d=60,expected_p=5.5)
 cmds,picks=recipe(12,20,False);execute_case('auto_external_M12',cmds,picks,{'diameter':'auto','pitch':'auto','length':'auto','clearance':'auto'},entry='external',expected_d=12,expected_p=1.75)
 cmds,picks=recipe();execute_case('default_M60_fine',cmds,picks,{},expected_d=60,expected_p=3,normalizes=False)
 holes=[step('solid.box',corner=[-90,-40,0],length=180,width=80,height=20,body_name='Part'),step('solid.hole',position=[-45,0,20],diameter=60),step('solid.hole',position=[45,0,20],diameter=60)]
 execute_case('two_holes_same_body_with_lead',holes,[('Part',[-15,0,18]),('Part',[75,0,18])],{'lead_in':True},expected_count=2,expected_p=3,lead=True)
 for internal in [True,False]:
  cmds,picks=recipe(axis='X',internal=internal);execute_case(('internal' if internal else 'external')+'_horizontal_lead',cmds,picks,{'lead_in':True},entry='internal' if internal else 'external',expected_p=3,lead=True)
 cmds,picks=recipe(internal=False);execute_case('duplicate_face_skipped',cmds,[('Part',[30,0,16]),('Part',[0,30,16])],entry='external',expected_count=1)
 mixed=[step('solid.box',corner=[-40,-40,0],length=80,width=80,height=20,body_name='A'),step('solid.hole',position=[0,0,20],diameter=60),step('solid.cylinder',base=[120,0,0],radius=30,height=20,body_name='B')]
 execute_case('second_target_rollback',mixed,[('A',[30,0,18]),('B',[150,0,18])],expect_error='not internal')
 cmds,picks=recipe();execute_case('invalid_parameter_rollback',cmds,picks,{'pitch':'missing_parameter'},expect_error='unknown')
 cmds,picks=recipe();execute_case('ambiguous_lead_midpoint_rollback',cmds,[('Part',[30,0,10])],{'lead_in':True},expect_error='pick close')
 print('All v0.2 runtime checks passed',flush=True)
if __name__=='__main__':main()
