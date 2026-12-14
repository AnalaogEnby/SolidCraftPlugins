"""Real-component regression for nested blend face labels; no plugin source edits."""
import pathlib,json,os,sys,math
os.environ['SOLIDCRAFT_CLI']=os.environ.get('SOLIDCRAFT_CLI','/workspace/work/release/bin/solidcraft-cli')
PACKAGE=sys.argv[1] if len(sys.argv)>1 else '/workspace/work/printable-threads-v021/dist/solidcraft-printable-threads'
ZIP=sys.argv[2] if len(sys.argv)>2 else '/workspace/work/printable-threads-v021/dist/solidcraft-printable-threads-0.2.1.zip'
sys.argv=[sys.argv[0],PACKAGE,ZIP]
import harness as h
summary=[]
def setup(c,blend,blind=False):
 c.execute('solid.cylinder',radius=10,height=20,body_name='Part')
 if blind:
  c.execute('solid.box',corner=[8,-3,4],length=10,width=6,height=8,operation='join',targets=['Part'])
  c.execute('solid.cylinder',radius=4,height=16,base=[0,0,4],operation='cut',targets=['Part'])
  c.execute('solid.fillet',edges=[[4,0,20]],radius=.5)
  p=[4,0,4.5]
 else:
  c.execute('solid.cylinder',radius=4,height=20,operation='cut',targets=['Part'])
  c.execute('solid.'+blend,edges=[[4,0,0]],**({'radius':.5} if blend=='fillet' else {'distance':.5}))
  p=[4,0,18]
 c.execute('select.set',items=[{'type':'face','body':'Part','point':p}])
for name,blend,blind in [('fixed_lower_fillet','fillet',False),('fixed_lower_chamfer','chamfer',False),('blind_floor_with_far_fillet','fillet',True)]:
 c=h.Client(name)
 try:
  setup(c,blend,blind)
  before=c.state();volume=c.measure()['total']['volume_mm3'];a=c.execute('plugin.inspect',path=PACKAGE)['approval']
  try:reply=c.execute('plugin.run',path=PACKAGE,approval=a,entry='internal',params={'diameter':'8','pitch':'1.25','length':'18' if not blind else '16','clearance':'0.15','lead_in':True,'lead_depth':'auto'})['result']
  except RuntimeError as e:
   assert blind,(name,str(e))
   after=c.state();v=c.measure()['total']['volume_mm3']
   assert before['timeline']==after['timeline'] and before['undo']==after['undo'] and v==volume
   summary.append({'test':name,'passed':True,'rejected':str(e),'rollback':True});continue
  assert not blind,'blind floor unexpectedly accepted'
  after=c.state();m=c.measure();v=m['total']['volume_mm3']
  assert m['body_count']==1 and m['bodies'][0]['closed']
  assert after['undo']==before['undo']+1
  assert all(not f.get('error') for f in after['timeline'])
  threads=[f for f in after['timeline'] if f.get('type')=='thread' or f.get('kind')=='thread']
  # Native definition count is checked by feature commands to avoid display kind spellings.
  definitions=[c.execute('timeline.inspect',feature=f['id']) for f in after['timeline']]
  ts=[f for f in definitions if f.get('type')=='thread']
  assert len(ts)==1 and ts[0]['definition']['modeled'] is True,(name,ts)
  assert len([f for f in definitions if f.get('type')=='cone'])==1
  depth=17*math.sqrt(3)/48*1.25;minor=8.3/2-5*math.sqrt(3)/16*1.25;e=.02
  c.execute('select.set',items=[{'type':'face','body':'Part','point':[minor+depth-e,0,20-e]}])
  surf=c.execute('selection.get',detail=True)['items'][0]['surface'];assert surf['type']=='cone' and abs(surf['half_angle_deg']-45)<1e-7,surf
  c.execute('select.clear')
  c.execute('edit.undo');assert abs(c.measure()['total']['volume_mm3']-volume)<1e-7
  c.execute('edit.redo');assert abs(c.measure()['total']['volume_mm3']-v)<1e-7
  c.execute('file.save_as',path=str(h.ROOT/(name+'.sc')),cache=False)
  summary.append({'test':name,'passed':True,'closed':True,'one_undo':True,'one_modeled_thread':True,'cone_half_angle':surf['half_angle_deg'],'volume':v,'reply':reply})
 finally:
  c.close();(h.ROOT/'fix-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
