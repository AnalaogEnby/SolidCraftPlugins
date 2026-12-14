"""Targeted checks of final Auto-mode length preservation and final guest bytes."""
import pathlib,json,hashlib
import test_plugin_v03 as v
h=v.h;ROOT=v.ROOT
c=h.Client('final_install')
try:
 digest=hashlib.sha256(h.ZIP.read_bytes()).hexdigest()
 installed=c.execute('plugin.install',path=str(h.ZIP),replace=True);h.PACKAGE=pathlib.Path(installed['folder'])
 assert installed['entries']==['solidcraft-printable-threads.thread']
 approval=c.execute('plugin.inspect',path=str(h.PACKAGE))['approval']
 v.record('final_zip_install',entries=installed['entries'],approval=approval)
finally:c.close()
v.case('final_auto_length5_top',v.two_rings,{'sizing':'Auto','length':'5','start':'Top'},spans=[[15,20],[0,5]],kinds=['internal','internal'],diameters=[60,60],pitches=[5.5,5.5])
v.case('final_auto_length_full',v.two_rings,{'sizing':'Auto','length':'auto','start':'Top'},spans=[[0,20],[0,5]],kinds=['internal','internal'],diameters=[60,60],pitches=[5.5,5.5])
v.case('final_mixed_auto_length5',lambda c:v.mixed(c,False,True),{'sizing':'Auto','length':'5','start':'Top'},spans=[[15,20],[15,20]],kinds=['internal','external'],diameters=[12,12],pitches=[1.75,1.75],designations=['M12.7x1.75','M12x1.75'])
v.case('final_mixed_same_body_lead',lambda c:v.mixed(c,True),{'start':'Top','external_start':'Bottom','lead_in':True},spans=[[4,24],[-20,0]],kinds=['internal','external'],diameters=[60,60],pitches=[3,3],designations=['M60.7x3','M60x3'],lead=True)
def incompatible(c):
 c.execute('solid.cylinder',radius=6,height=10,body_name='A');c.execute('solid.cylinder',radius=7,height=10,base=[30,0,0],body_name='B');v.ring(c,'Female',diam=10.2,length=10,base=(70,0,0))
 return [('A',[6,0,9]),('B',[37,0,9]),('Female',[75.1,0,9])]
v.case('final_auto_incompatible_mixed_rollback',incompatible,{'sizing':'Auto'},error=True)
(ROOT/'results/final-targeted-summary.json').write_text(json.dumps(v.SUMMARY,indent=2)+'\n')
receipt={'version':'0.3.0','component_sha256':hashlib.sha256((h.PACKAGE/'plugin.wasm').read_bytes()).hexdigest(),'manifest_sha256':hashlib.sha256((h.PACKAGE/'plugin.json').read_bytes()).hexdigest(),'zip_at_install_sha256':digest,'approval':approval,'checks':len(v.SUMMARY)}
(ROOT/'results/final-tested-build.json').write_text(json.dumps(receipt,indent=2)+'\n')
base=json.loads((ROOT/'results/fullflow-basis-summary.json').read_text())
(ROOT/'results/all-summary.json').write_text(json.dumps(base+v.SUMMARY,indent=2)+'\n')
print('Final targeted checks passed',len(v.SUMMARY),flush=True)
