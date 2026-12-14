import pathlib,json,os,sys,collections
os.environ['SOLIDCRAFT_CLI']='/workspace/work/release/bin/solidcraft-cli'
sys.argv=[sys.argv[0],'/workspace/work/printable-threads-v02/dist/solidcraft-printable-threads','/workspace/work/printable-threads-v02/dist/solidcraft-printable-threads-0.2.0.zip']
import harness as h
c=h.Client('split_top')
try:
 c.execute('solid.box',corner=[-40,-40,0],length=80,width=80,height=20,body_name='Part')
 c.execute('solid.box',corner=[-1,-40,1],length=2,width=80,height=19,operation='cut',targets=['Part'])
 c.execute('solid.hole',position=[-20,0,20],diameter=12)
 c.execute('select.set',items=[{'type':'face','body':'Part','point':[-14,0,18]}])
 sel=c.execute('selection.get',detail=True);f=c.execute('model.faces',body='Part');e=c.execute('model.edges',body='Part')
 names=collections.Counter(x.get('name') for x in f['faces'])
 print('duplicate labels',{k:v for k,v in names.items() if v>1},flush=True)
 c.execute('file.save_as',path=str(h.ROOT/'split-top-base.sc'),cache=False)
 approval=c.execute('plugin.inspect',path=str(h.PACKAGE))['approval']
 before=c.state();vb=c.measure()['total']['volume_mm3']
 try:
  result=c.execute('plugin.run',path=str(h.PACKAGE),approval=approval,entry='internal',params={'diameter':'12','pitch':'1.75','length':'20','clearance':'0.35','lead_in':True,'lead_depth':'auto'})
  error=None
 except RuntimeError as ex:result=None;error=str(ex)
 after=c.state();va=c.measure()['total']['volume_mm3']
 report={'selected':sel,'faces':f,'edges':e,'duplicate_names':{k:v for k,v in names.items() if v>1},'error':error,'result':result,'rollback':before['timeline']==after['timeline'] and before['undo']==after['undo'] and vb==va,'volume_before':vb,'volume_after':va}
 (h.ROOT/'split-top-report.json').write_text(json.dumps(report,indent=2)+'\n')
 print(error or result,flush=True);print('rollback',report['rollback'])
finally:c.close()
