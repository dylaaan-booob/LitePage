// PROTOTYPE · 同栏内，每段原页墨迹只输出一次。
function decide(units,mode='group'){
 const blocks=[]
 for(const q of units){
  let why=[]
  if(q.images)why.push('位图')
  if(q.paths>=8)why.push(q.form?'Form 内图形密集':'矢量图形密集')
  if(mode!=='objects'){
   if(q.wide)why.push('跨栏带')
   if(!q.lines)why.push('有墨迹无投影文字')
   if(q.inset>=24)why.push('整块内缩')
   if(!(mode==="prose" && q.full>=3) && q.dense>=2 && q.dense*2>=q.lines)why.push('多行高低交错')
   if(q.caption)why.push('题注或算法')
  }
  blocks.push({...q,why,pic:!!why.length})
 }
 if(mode!=='objects'){
  for(let j=0;j<blocks.length;j++){
   let a=blocks[j]
   if(!a.pic)continue
   let count=0
   for(let b of blocks.slice(j+1)){
    if(a.zone!==b.zone)break
    if(b.pic){
     if(count<=(mode==='split'?2:3))for(let h=j+1;blocks[h]!==b;h++){
      blocks[h].pic=true;blocks[h].why.push('相邻截图间的短文字')
     }
     break
    }
    count+=b.lines
   }
  }
  for(let j=1;j<blocks.length;j++){
   let a=blocks[j-1],b=blocks[j]
   if(a.zone===b.zone && a.pic && b.lines<=3 && b.line && b.box[1]-a.box[3]<34 && !b.pic){
    b.pic=true;b.why.push('紧邻图形的短段含长横线')
   }
  }
 }
 let out=[]
 for(let q of blocks){
  let p=out.at(-1)
  if(q.pic && p?.pic && p.zone===q.zone){
   p.box=[Math.min(q.box[0],p.box[0]),p.box[1],Math.max(q.box[2],p.box[2]),q.box[3]]
   p.why=[...new Set([...p.why,...q.why])]
   p.lines+=q.lines
  }else out.push({...q})
 }
 return out
}
