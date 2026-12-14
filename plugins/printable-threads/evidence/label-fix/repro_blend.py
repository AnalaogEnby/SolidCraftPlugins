import pathlib,json,os,sys,collections
os.environ['SOLIDCRAFT_CLI']='/workspace/work/release/bin/solidcraft-cli'
sys.argv=[sys.argv[0],'/workspace/work/printable-threads-v02/dist/solidcraft-printable-threads','/workspace/work/printable-threads-v02/dist/solidcraft-printable-threads-0.2.0.zip']
import harness as h
for blend in ['fillet','chamfer']:
 c=h.Client('blend_'+blend)
 try:
  c.execute('solid.cylinder',radius=10,height=20,body_name='Part')
  c.execute('solid.cylinder',radius=4,height=20,operation='cut',targets=['Part'])
  c.execute('solid.'+blend,edges=[[4,0,0]],**({'radius':.5} if blend=='fillet' else {'distance':.5}))
  c.execute('select.set',items=[{'type':'face','body':'Part','point':[4,0,18]}])
  sel=c.execute('selection.get',detail=True);f=c.execute('model.faces',body='Part');e=c.execute('model.edges',body='Part')
  names=collections.Counter(x.get('name') for x in f['faces'])
  print(blend,'names',[x.get('name') for x in f['faces']],flush=True)
  c.execute('file.save_as',path=str(h.ROOT/('blend_'+blend+'-base.sc')),cache=False)
  approval=c.execute('plugin.inspect',path=str(h.PACKAGE))['approval']
  before=c.state();vb=c.measure()['total']['volume_mm3']
  try:
   result=c.execute('plugin.run',path=str(h.PACKAGE),approval=approval,entry='internal',params={'diameter':'8','pitch':'1.25','length':'18','clearance':'0.15','lead_in':True,'lead_depth':'auto'})
   error=None
  except RuntimeError as ex:result=None;error=str(ex)
  after=c.state();va=c.measure()['total']['volume_mm3']
  report={'selected':sel,'faces':f,'edges':e,'duplicate_names':{k:v for k,v in names.items() if v>1},'error':error,'result':result,'rollback':before['timeline']==after['timeline'] and before['undo']==after['undo'] and vb==va,'volume_before':vb,'volume_after':va}
  (h.ROOT/('blend_'+blend+'-report.json')).write_text(json.dumps(report,indent=2)+'\n')
  print(blend,error or 'SUCCESS',flush=True);print('rollback',report['rollback'],flush=True)
 except Exception as ex:print(blend,'SETUPERROR',ex,flush=True)
 finally:c.close()
