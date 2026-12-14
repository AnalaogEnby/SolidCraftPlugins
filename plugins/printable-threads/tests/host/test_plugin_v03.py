#!/usr/bin/env python3
"""Native SolidCraft 0.42.0 tests of the unified Printable Threads 0.3 guest."""
import os,sys,json,pathlib,math,hashlib
import harness as h
ROOT=h.ROOT
SUMMARY=[]
def record(name,**fields):
 SUMMARY.append({'test':name,'passed':True,**fields});(ROOT/'results'/'summary.json').write_text(json.dumps(SUMMARY,indent=2)+'\n');print('PASS',name,fields,flush=True)
def close(c):c.close()
def world_span(info,coord):
 a=info['axis'];o=info['axis_point'];lo=info['start'];hi=info['end'];return sorted([o[coord]+a[coord]*lo,o[coord]+a[coord]*hi])
def same(a,b):return len(a)==len(b) and all(abs(x-y)<1e-6 for x,y in zip(a,b))
def ring(c,name,diam=60,length=20,base=(0,0,0),axis=(0,0,1)):
 c.execute('solid.cylinder',radius=diam/2+max(4,diam/6),height=length,base=list(base),axis=list(axis),body_name=name)
 c.execute('solid.cylinder',radius=diam/2,height=length,base=list(base),axis=list(axis),operation='cut',targets=[name])
def two_rings(c):
 ring(c,'Long',length=20);ring(c,'Short',length=5,base=(120,0,0))
 return [('Long',[30,0,.5]),('Short',[150,0,.5])]
def two_blind_holes(c):
 c.execute('solid.box',corner=[-90,-40,0],length=180,width=80,height=20,body_name='Part')
 c.execute('solid.hole',position=[-45,0,20],diameter=60,depth=20)
 c.execute('solid.hole',position=[45,0,20],diameter=60,depth=5)
 return [('Part',[-15,0,.5]),('Part',[75,0,15.5])]
def mixed(c,same_body=False,small=False):
 if same_body:
  c.execute('solid.cylinder',radius=30,height=20,base=[0,0,-20],body_name='Part')
  c.execute('solid.cylinder',radius=40,height=24,operation='join',targets=['Part'])
  c.execute('solid.hole',position=[0,0,24],diameter=60,depth=20)
  return [('Part',[30,0,22]),('Part',[30,0,-18])]
 if small:
  ring(c,'Female',diam=10.2)
  c.execute('solid.cylinder',radius=6,height=20,base=[40,0,0],body_name='Male')
  return [('Female',[5.1,0,.5]),('Male',[46,0,.5])]
 ring(c,'Female')
 c.execute('solid.cylinder',radius=30,height=20,base=[120,0,0],body_name='Male')
 return [('Female',[30,0,.5]),('Male',[150,0,.5])]
def blend_fixture(c,blind=False):
 c.execute('solid.cylinder',radius=10,height=20,body_name='Part')
 if blind:
  c.execute('solid.box',corner=[8,-3,4],length=10,width=6,height=8,operation='join',targets=['Part'])
  c.execute('solid.cylinder',radius=4,height=16,base=[0,0,4],operation='cut',targets=['Part'])
  c.execute('solid.fillet',edges=[[4,0,20]],radius=.5)
  return [('Part',[4,0,4.5])]
 c.execute('solid.cylinder',radius=4,height=20,operation='cut',targets=['Part'])
 c.execute('solid.fillet',edges=[[4,0,0]],radius=.5)
 return [('Part',[4,0,18])]

def case(name,make,params=None,spans=None,coord=2,kinds=None,diameters=None,pitches=None,designations=None,error=False,lead=False):
 c=h.Client(name)
 try:
  picks=make(c)
  c.execute('select.set',items=[{'type':'face','body':b,'point':p} for b,p in picks])
  before=c.state();volume=c.measure()['total']['volume_mm3'];approval=c.execute('plugin.inspect',path=str(h.PACKAGE))['approval']
  try:r=c.execute('plugin.run',path=str(h.PACKAGE),approval=approval,entry='thread',params=params or {})['result']
  except RuntimeError as e:
   if not error:raise
   after=c.state();v=c.measure()['total']['volume_mm3']
   assert before['timeline']==after['timeline'] and before['undo']==after['undo'] and abs(volume-v)<1e-7
   record(name,error=str(e),rollback=True);return
  assert not error,'Expected refusal'
  after=c.state();m=c.measure();v=m['total']['volume_mm3']
  assert r['count']==len(picks),(name,r)
  assert after['undo']==before['undo']+1
  assert all(b['closed'] for b in m['bodies'])
  assert all(not f.get('error') for f in after['timeline'])
  definitions=[c.execute('timeline.inspect',feature=f['id']) for f in after['timeline']]
  native_threads=[f for f in definitions if f.get('type')=='thread']
  assert len(native_threads)==len(picks),'No cosmetic duplicate or left-over detection probe'
  detail=[]
  for i,t in enumerate(r['threads']):
   info=t['resolved_thread'];actual_kind='internal' if info['internal'] else 'external'
   assert t['kind']==actual_kind,(name,t)
   if kinds:assert actual_kind==kinds[i],(name,actual_kind)
   if diameters:assert abs(t['nominal_diameter_mm']-diameters[i])<1e-6,(name,t)
   if pitches:assert abs(t['pitch_mm']-pitches[i])<1e-7,(name,t)
   if designations:assert t['effective_designation']==designations[i],(name,t)
   span=world_span(info,coord)
   if spans:assert same(span,spans[i]),(name,i,span,spans[i],t)
   assert t['lead_in']==lead,(name,t)
   assert abs(t['actual_length_mm']-(info['end']-info['start']))<1e-7
   feature=c.execute('timeline.inspect',feature=t['native_thread_feature'])
   assert feature['definition']['modeled'] is True
   assert feature['definition']['designation']==t['effective_designation']
   detail.append({'body':t['body'],'kind':actual_kind,'designation':t['effective_designation'],'world_span':span,'start_mode':t.get('start_mode'),'start_point':t.get('start_point'),'start_reference_axis':t.get('start_reference_axis'),'actual_length_mm':t['actual_length_mm']})
  assert c.execute('selection.get',detail=True)['count']==0
  c.execute('edit.undo');assert abs(c.measure()['total']['volume_mm3']-volume)<1e-6
  c.execute('edit.redo');assert abs(c.measure()['total']['volume_mm3']-v)<1e-6
  c.execute('file.save_as',path=str(ROOT/'results'/f'{name}.sc'),cache=False)
  record(name,threads=detail,one_undo=True,closed=True,volume_before=volume,volume_after=v)
 finally:close(c)

def main():
 zip_digest_at_install=hashlib.sha256(h.ZIP.read_bytes()).hexdigest()
 c=h.Client('install')
 try:
  dry=c.execute('plugin.install',path=str(h.ZIP),dry_run=True);assert dry['version']=='0.3.0'
  installed=c.execute('plugin.install',path=str(h.ZIP),replace=True);h.PACKAGE=pathlib.Path(installed['folder'])
  assert installed['entries']==['solidcraft-printable-threads.thread'],installed
  schema=c.execute('engine.describe',command=installed['entries'][0])
  assert schema['input'] is not None
  record('one_entry_install',entries=installed['entries'],approval=c.execute('plugin.inspect',path=str(h.PACKAGE))['approval'])
 finally:close(c)
 case('different_depth_top',two_rings,{'start':'Top','length':'5'},spans=[[15,20],[0,5]],kinds=['internal','internal'])
 case('different_depth_bottom',two_rings,{'start':'Bottom','length':'5'},spans=[[0,5],[0,5]],kinds=['internal','internal'])
 case('different_depth_picked',two_rings,{'start':'Picked end','length':'5'},spans=[[0,5],[0,5]],kinds=['internal','internal'])
 case('same_body_depth_top',two_blind_holes,{'start':'Top','length':'5'},spans=[[15,20],[15,20]],kinds=['internal','internal'])
 case('same_body_depth_bottom',two_blind_holes,{'start':'Bottom','length':'5'},spans=[[0,5],[15,20]],kinds=['internal','internal'])
 def reversed_z(c):ring(c,'Part',base=(0,0,20),axis=(0,0,-1));return [('Part',[30,0,.5])]
 case('reversed_native_axis_top',reversed_z,{'start':'Top','length':'5'},spans=[[15,20]],kinds=['internal'])
 def horizontal_x(c):ring(c,'Part',axis=(1,0,0));return [('Part',[.5,30,0])]
 case('horizontal_x_top',horizontal_x,{'start':'Top','length':'5'},coord=0,spans=[[15,20]],kinds=['internal'])
 def reversed_y(c):ring(c,'Part',base=(0,20,0),axis=(0,-1,0));return [('Part',[30,.5,0])]
 case('horizontal_y_reversed_top',reversed_y,{'start':'Top','length':'5'},coord=1,spans=[[15,20]],kinds=['internal'])
 case('mixed_manual_two_bodies',mixed,{'start':'Top'},spans=[[0,20],[0,20]],kinds=['internal','external'],diameters=[60,60],pitches=[3,3],designations=['M60.7x3','M60x3'])
 case('mixed_manual_same_body',lambda c:mixed(c,True),{'start':'Top','external_start':'Bottom','lead_in':True},spans=[[4,24],[-20,0]],kinds=['internal','external'],diameters=[60,60],pitches=[3,3],designations=['M60.7x3','M60x3'],lead=True)
 case('mixed_auto_drill_and_shaft',lambda c:mixed(c,False,True),{'sizing':'Auto','start':'Top','length':'auto'},spans=[[0,20],[0,20]],kinds=['internal','external'],diameters=[12,12],pitches=[1.75,1.75],designations=['M12.7x1.75','M12x1.75'])
 case('fillet_label_regression',blend_fixture,{'diameter':'8','pitch':'1.25','length':'18','clearance':'0.15','lead_in':True,'start':'Top'},spans=[[2,20]],kinds=['internal'],diameters=[8],pitches=[1.25],lead=True)
 case('blind_floor_still_refused',lambda c:blend_fixture(c,True),{'diameter':'8','pitch':'1.25','length':'16','clearance':'0.15','lead_in':True,'start':'Bottom'},error=True)
 def incompatible_shafts(c):
  c.execute('solid.cylinder',radius=6,height=10,body_name='A');c.execute('solid.cylinder',radius=7,height=10,base=[30,0,0],body_name='B');ring(c,'Female',diam=10.2,length=10,base=(70,0,0));return [('A',[6,0,9]),('B',[37,0,9]),('Female',[75.1,0,9])]
 case('auto_mismatched_shafts_rollback',incompatible_shafts,{'sizing':'Auto'},error=True)
 # Receipt identifies exact installed executable bytes, rather than just version text.
 receipt={'version':'0.3.0','package':str(h.PACKAGE),'component_sha256':hashlib.sha256((h.PACKAGE/'plugin.wasm').read_bytes()).hexdigest(),'manifest_sha256':hashlib.sha256((h.PACKAGE/'plugin.json').read_bytes()).hexdigest(),'zip_at_install_sha256':zip_digest_at_install,'checks':len(SUMMARY)}
 (ROOT/'results'/'tested-build.json').write_text(json.dumps(receipt,indent=2)+'\n')
 print('All v0.3 runtime checks passed',len(SUMMARY),flush=True)
if __name__=='__main__':main()
