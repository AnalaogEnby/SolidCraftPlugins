"""Read back native analytic lead-in surfaces saved by the final mixed test."""
import json,math
import harness as h
c=h.Client('verify_final_saved_cones')
try:
 c.execute('doc.open',path=str(h.ROOT/'results/final_mixed_same_body_lead.sc'))
 d=17*math.sqrt(3)/48*3;minor=60.7/2-5*math.sqrt(3)/16*3
 results=[]
 for kind,point in [('internal',[minor+d-.02,0,24-.02]),('external',[30-d+.02,0,-20+.02])]:
  c.execute('select.set',items=[{'type':'face','body':'Part','point':point}])
  surface=c.execute('selection.get',detail=True)['items'][0]['surface']
  assert surface['type']=='cone',surface
  assert abs(surface['half_angle_deg']-45)<1e-7,surface
  results.append({'kind':kind,'point':point,'surface':surface,'passed':True})
 (h.ROOT/'results/final-cone-surfaces.json').write_text(json.dumps(results,indent=2)+'\n')
 print(json.dumps(results,indent=2))
finally:c.close()
