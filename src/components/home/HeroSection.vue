<script setup>
import profile, { link } from '@/profile.js'
import BaseIcon from '../common/BaseIcon.vue'

const [first, second, ...rest] = profile.name.split(' ')
const portfolio = '/assets/portfolio.pdf'
</script>

<template>
  <section id="about" class="hero">
    <div class="intro">
      <h1>{{ first }} {{ second }}<br>{{ rest.join(' ') }}</h1>
      <div class="focus">{{ profile.focus }}</div>
      <p>{{ profile.intro }}</p>
      <div class="actions">
        <a class="primary" :href="portfolio" download="M-Rifqi-Dzaky-Azhad-Portfolio.pdf"><BaseIcon name="download" /> Download portfolio</a>
        <a class="secondary" :href="link('GitHub')"><BaseIcon name="github" /> GitHub <BaseIcon name="arrow" /></a>
      </div>
    </div>
    <div class="portrait"><img src="/images/portrait.webp" :alt="profile.name" fetchpriority="high"></div>
  </section>
</template>

<style scoped>
.hero{display:grid;grid-template-columns:56% 44%;position:relative;isolation:isolate;color:white}
.hero:after{content:"";position:absolute;inset:0 calc(0px - var(--outer));background:linear-gradient(103deg,#101415 33%,#102f30 67%,#17685f);z-index:-1}
.intro{position:relative;z-index:1;padding:clamp(48px,5vw,76px) 0}
h1{font-size:clamp(60px,7.3vw,109px);line-height:.96;margin:0 0 22px;letter-spacing:-.061em}
.focus{font-size:clamp(16px,1.75vw,28px);font-weight:500;letter-spacing:-.033em;margin-bottom:24px;text-wrap:balance}
p{font-size:clamp(18px,1.43vw,22px);max-width:min(27em,93%);line-height:1.43;color:white;letter-spacing:-.022em}
.primary{background:white;color:#121315}
.primary:hover{background:#b9ede3}
.secondary{border-color:#afbab7}
.secondary:hover{background:#ffffff20}
.portrait{margin-right:calc(0px - var(--outer));position:relative;display:flex}
/* The pattern keeps its proportions, so it fades out on the left and runs past
   the window edge when the column is narrow. Safari needs the explicit height. */
.portrait:before{content:"";flex:none;height:100%;margin-left:auto;aspect-ratio:97/90;background:url(@/assets/patterns/cover-wave.svg) center/cover}
.portrait img{position:absolute;bottom:0;left:2%;width:min(96%,600px);max-height:91%;object-fit:contain;object-position:bottom}
@media(max-width:950px){
 .hero{grid-template-columns:57% 43%}
 .portrait img{width:100%;left:0}
}
@media(max-width:760px){
 .hero{display:flex;flex-direction:column}
 .hero:after{background:linear-gradient(#101415 37%,#102f30 67%,#17685f)}
 .intro{padding:38px 0 20px}
 h1{font-size:clamp(47px,13.5vw,84px);margin:0 0 16px}
 .focus{font-size:clamp(14px,3.87vw,23px);margin-bottom:17px;letter-spacing:-.04em}
 p{max-width:31em;font-size:18px}
 .actions{margin-top:24px;row-gap:12px}
 .portrait{height:clamp(245px,71vw,370px);margin-inline:calc(0px - var(--outer))}
 .portrait:before{width:100%;mask-image:linear-gradient(transparent,#000 50%)}
 .portrait img{left:50%;transform:translateX(-50%);height:94%;width:auto;max-height:94%}
}
</style>
