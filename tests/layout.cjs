const {chromium}=require("playwright");
const output=process.env.STAGE || require('node:path').resolve(__dirname,'../../../portofolio/temp/site-261215');require('node:fs').mkdirSync(output,{recursive:true});
(async()=>{
let b=await chromium.launch({executablePath:process.env.CHROMIUM,args:['--no-sandbox']});
try{
let p=await b.newPage({reducedMotion:"reduce"}),url="http://127.0.0.1:4167/";
p.on("response",r=>{if(r.status()>=400)console.log(r.status(),r.url())});
await p.route('**/assets/app.js',r=>r.abort()); // this file checks the HTML version
await p.goto(url);
const sizes=[1440,390,320,768,1024,1920,800,430];
const pages=[...await p.locator('.project').evaluateAll(el=>el.map(a=>a.href))];
for(let i=0;i<pages.length+1;i++){
if(i)await p.goto(pages[i-1]);
await p.evaluate(async()=>{await document.fonts.ready;await Promise.all([...document.images].map(e=>{e.loading='eager';return e.decode()}))});
for(let w of sizes){
await p.setViewportSize({width:w,height:w<500?844:950});
let over=await p.evaluate(()=>[...document.querySelectorAll("img,h1,h2,h3,h4,p,a,section,fieldset")].filter(x=>x.getBoundingClientRect().right>innerWidth+1||x.getBoundingClientRect().left<-1).map(e=>[e.tagName,e.className,e.innerText?.slice(0,10)]));
if(over.length)console.log(i,w,over);
if(!i&&[390,1440,768,1024].includes(w)||i&&[390,1440].includes(w))await p.screenshot({path:output+'/p'+i+'-'+w+'.png',fullPage:true});
if(!i&&w===1440)await p.screenshot({path:output+'/top.png'});
}
if(!i)for(let f of ['Research','Engineering','All']){await p.locator('label',{hasText:f}).click();console.log(f,await p.locator('.project:visible').count())}
}
}finally{await b.close()}
})()
