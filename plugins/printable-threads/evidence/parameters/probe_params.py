from pathlib import Path
import os,json,subprocess
R=Path(__file__).parent
ENV={**os.environ,'XDG_DATA_HOME':str(R/'data'),'XDG_CONFIG_HOME':str(R/'config'),'XDG_CACHE_HOME':str(R/'cache')}
CLI='/workspace/work/release/bin/solidcraft-cli'
def run(name,steps,allow=False):
 p=R/(name+'.json');p.write_text(json.dumps(steps,indent=2)+'\n')
 a=[CLI,'run',str(p),'--results','--json-out',str(R/(name+'-results.json')),'--save',str(R/(name+'.sc'))]
 if allow:a.append('--allow-errors')
 out=subprocess.run(a,env=ENV,capture_output=True,text=True,timeout=180)
 (R/(name+'-stdout.txt')).write_text(out.stdout);(R/(name+'-stderr.txt')).write_text(out.stderr)
 print(name,'exit',out.returncode,out.stderr.strip()[:500])
 return json.loads((R/(name+'-results.json')).read_text()) if (R/(name+'-results.json')).exists() else None

def s(c,**p):return {'command':c,'params':p}
base=[s('parameters.add',name='ThreadDiameter',expression=60,unit='mm'),s('parameters.add',name='ThreadPitch',expression=3,unit='mm'),s('parameters.add',name='ThreadClearance',expression=.35,unit='mm'),s('parameters.add',name='ThreadLength',expression=8,unit='mm')]
exprs=[s('expr.evaluate',expression=x,kind='length',unit='mm') for x in ['ThreadDiameter + 2 * ThreadClearance','ThreadPitch','ThreadLength','UnknownParameter','3 cm','ThreadClearance + 1 deg']]
run('expressions',base+exprs)
geom=[s('solid.box',corner=[-40,-40,0],length=80,width=80,height=20,body_name='Part'),s('solid.hole',position=[0,0,20],diameter=60)]
thread=s('solid.thread',face=[30,0,18],designation='M60.7x3',length='ThreadLength',modeled=True)
steps=base+geom+[thread,s('timeline.inspect',feature=3),s('inspect.measure'),s('parameters.users',name='ThreadLength'),s('parameters.change',name='ThreadLength',expression=12),s('inspect.measure'),s('timeline.inspect',feature=3),s('parameters.change',name='ThreadDiameter',expression=62),s('parameters.change',name='ThreadPitch',expression=4),s('parameters.change',name='ThreadClearance',expression=.5),s('timeline.inspect',feature=3),s('inspect.measure')]
run('native_length_link',steps)
run('designation_expression_refused',base+geom+[s('solid.thread',face=[30,0,18],designation='M(ThreadDiameter + 2 * ThreadClearance)xThreadPitch',length=8,modeled=True)],True)
run('designation_text_parameter_refused',[s('parameters.add',name='ThreadDesignation',expression='M60.7x3',unit='text')]+geom+[s('solid.thread',face=[30,0,18],designation='ThreadDesignation',length=8,modeled=True)],True)
