import pathlib,json,os,sys
os.environ['SOLIDCRAFT_CLI']='/workspace/work/release/bin/solidcraft-cli'
sys.argv=[sys.argv[0],'/workspace/work/printable-threads-v021/dist/solidcraft-printable-threads','/workspace/work/printable-threads-v021/dist/solidcraft-printable-threads-0.2.1.zip']
import harness as h
cmds=[h.step('solid.box',corner=[-30,-15,0],length=60,width=30,height=20,body_name='Part'),h.step('solid.hole',position=[-15,0,20],diameter=8),h.step('solid.hole',position=[15,0,20],diameter=8),h.step('solid.fillet',edges=[[-11,0,0],[19,0,0]],radius=.5)]
h.execute_case('two_upper_mouths_lower_fillets',cmds,[('Part',[-11,0,18]),('Part',[19,0,18])],{'diameter':'8','pitch':'1.25','length':'18','clearance':'.15','lead_in':True,'lead_depth':'auto'},expected_d=8,expected_p=1.25,expected_count=2,lead=True)
(h.ROOT/'multi-fix-summary.json').write_text(json.dumps(h.SUMMARY,indent=2)+'\n')
