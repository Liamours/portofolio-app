const {chromium}=require('playwright'),assert=require('node:assert/strict'),fs=require("fs");
(async()=>{
const b=await chromium.launch({executablePath:process.env.CHROMIUM,args:['--no-sandbox']})
try{
let p=await b.newPage({javaScriptEnabled:false,reducedMotion:'reduce'}),base="http://127.0.0.1:4167/"
const pages=['',...fs.readdirSync('dist/projects').map(x=>'projects/'+x+'/')],links=new Set()
for(const page of pages){
 const res=await p.goto(base+page)
 assert.equal(res.status(),200)
 if(page&&fs.readFileSync('dist/'+page+'index.html','utf8').includes('http-equiv')){
 await p.waitForURL(url=>!!url.hash)
 assert.equal(await p.locator(new URL(p.url()).hash).count(),1)
 }
 if(!page){
 let [download]=await Promise.all([p.waitForEvent("download"),p.locator('[download]').click()])
 assert.deepEqual(fs.readFileSync(await download.path()),fs.readFileSync(require('node:path').resolve(__dirname,'../../..')+'/portofolio/documents/portofolio/rifqi-portofolio-261215.pdf'))
 }
 for(let u of await p.locator('a,link,img').evaluateAll(el=>el.map(e=>e.href||e.src)))if(u.startsWith(base))links.add(u)
}
for(let u of links){
 const res=await p.request.get(u);assert.equal(res.status(),200,u)
 const hash=new URL(u).hash.slice(1)
 if(hash)assert((await res.text()).includes('id="'+hash+'"'),u)
}
console.log(pages.length+' routes, '+links.size+' internal links and resources, exact PDF download with JS disabled.')
}finally{await b.close()}})()
