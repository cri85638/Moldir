import json,sys,collections
p=json.load(open(sys.argv[1])); n={x['id']:x for x in p['nodes']}; own=collections.Counter(); dt=p['timeDeltas']
for s,d in zip(p['samples'],dt): own[n[s]['callFrame']['functionName'] or '?']+=d
tot=sum(own.values())
for k,v in own.most_common(22): print('%5.1f%% %7.0f ms  %s'%(100*v/tot,v/1000,k[:150]))
