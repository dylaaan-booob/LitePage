"""一次性决策原型。读取本地研究缓存，输出选页 Markdown 和可离线对照页。"""
import json,base64,subprocess,collections,re,io
import numpy as np
from PIL import Image
from pathlib import Path
cases={'1512.03385':('ResNet',[4,5]),'1412.6980':('Adam',[6,7]),'1406.2661':('GAN',[4,5]),'1706.03762':('Transformer',[4]),'1607.04573':('1607.04573',[4]),'2010.11929':('ViT',[3])}
Z=collections.defaultdict(list)
for i,n,k,y,z,rs in map(json.loads,open('base/extended')):
 if i in cases and n in cases[i][1]: Z[i,n].append((k,y,z,rs))
O={}
for d in map(json.loads,open('objects.jsonl')):
 key=Path(d['pdf']).stem,d['page']
 if key in Z:O[key]=d['objs']
def objects(objs):
 tree={tuple(o['path']):o for o in objs}
 for path,o in tree.items():
  if o['kind'] in ('Form','Text'):continue
  a,b,c,d=o['box']
  for j in range(1,len(path)+1):
   for l,t,r,u in filter(None,tree[path[:j]]['clips'] or []):
    a,b,c,d=max(a,l),max(b,t),min(c,r),min(d,u)
  if a<c and b<d:yield o['kind'],a,b,c,d,len(path)>1
def encode(im):
 buf=io.BytesIO();im.convert('RGB').save(buf,'JPEG',quality=91)
 return 'data:image/jpeg;base64,'+base64.b64encode(buf.getvalue()).decode()
def units(i,n,im):
 lanes=json.load(open(f'base/prev/out/{i}/trace.json'))['pages'][n-1]['lanes']
 ink=np.asarray(im.convert('L'))<245
 objs=list(objects(O[i,n]))
 for zone,(k,y,z,rs) in enumerate(Z[i,n]):
  mid=round(lanes[0][1]+lanes[-1][0])
  l,r=mid if k==2 else 0,mid if k==1 else im.width
  top,bot=round(y*2),min(round(z*2),im.height)
  left=lanes[max(0,k-1)][0]
  mask=ink[top:bot,l:r].any(1)
  gaps=np.diff(np.r_[0,~mask,0]).nonzero()[0].reshape(-1,2).tolist()
  cuts=[top]+[top+(s+e)//2 for s,e in gaps if e-s>=9 and s and e<len(mask)]+[bot]
  for a,b in zip(cuts,cuts[1:]):
   ys,xs=ink[a:b,l:r].nonzero()
   if not len(xs):continue
   t,u=int(a+ys.min()),int(a+ys.max()+1)
   rows=[q for q in rs if a<=2*q[1]+6<b and q[5].strip()]
   v='\n'.join(q[5] for q in rows)
   if v.strip()==str(n) and t>im.height*.88:continue
   hits=[(kind,nested) for kind,x,h,w,j,nested in objs if l< x+w < r and t<=h+j<=u and (w-x>3 or j-h>3 or (w-x>1 and j-h>1))]
   paths=sum(kind=='Path' for kind,_ in hits)
   images=sum(kind=='Image' for kind,_ in hits)
   inset=min((q[0] for q in rows),default=left)-left
   dense=sum(q[1]-p[1]<7 for p,q in zip(rows,rows[1:]))
   caption=bool(re.match(r'^(Figure|Fig\.?|Table|Algorithm)\s*\d+[:. ]',v,re.I))
   yield dict(zone=zone,k=k,full=sum(abs(q[0]-left)<5 and q[2]-left>.85*(lanes[max(0,k-1)][1]-left) for q in rows),box=[max(l,int(l+xs.min())-5),max(a,t-5),min(r,int(l+xs.max()+6)),min(b,u+5)],v=v,lines=len(rows),wide=k==0 and len(lanes)>1,line=any(kind=="Path" and w-x>0.8*(lanes[max(0,k-1)][1]-left) and j-h<3 and l<x+w<r and t<=h+j<=u for kind,x,h,w,j,_ in objs),paths=paths,images=images,form=any(h for _,h in hits),inset=round(inset),dense=dense,caption=caption)
pages=[]
for i,(name,ns) in cases.items():
 for n in ns:
  im=Image.open(f'base/cache/{i}-{n}.png')
  units0=list(units(i,n,im))
  pages.append(dict(i=i,name=name,n=n,units=units0))
  print(name,n,' '.join(f"{q['box'][1]//2}:{q['lines']}/{q['paths']}/{q['inset']}/{q['dense']}:{q['v'][:6]}" for q in units0))
model=Path('model.js').read_text()
modes=['group','split','objects','prose']
plans=json.loads(subprocess.check_output(['node','-e',model+"""
const pages=JSON.parse(require('fs').readFileSync(0,'utf8'))
console.log(JSON.stringify(pages.map(p=>['group','split','objects','prose'].map(m=>decide(p.units,m)))))
"""],input=json.dumps(pages).encode()))
docs=collections.defaultdict(list)
for p,variants in zip(pages,plans):
 i,n=p['i'],p['n']
 im=Image.open(f'base/cache/{i}-{n}.png')
 p['src']=encode(im)
 for mode,blocks in zip(modes,variants):
  folder=Path('out')/mode/p['name']
  (folder/'img').mkdir(exist_ok=True,parents=True)
  for j,b in enumerate(blocks,1):
   if b['pic']:
    path=f'img/p{n}-{j}.png'
    im.crop(b['box']).save(folder/path)
    docs[folder].append(f'![]({path})')
   elif b['v']:docs[folder].append(b['v'])
  print(p['name'],n,mode,' '.join(f"{b['box'][1]//2}-{b['box'][3]//2}" if b['pic'] else str(b['lines']) for b in blocks))
for f,doc in docs.items():(f/'paper.md').write_text('\n\n'.join(doc)+'\n')
Path('review.html').write_text(Path('shell.html').read_text().replace('/*MODEL*/',model).replace('/*DATA*/',json.dumps(pages).replace('</','<\\/')))
