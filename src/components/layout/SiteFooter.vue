<script setup>
import profile, { link } from '@/profile.js'
import BaseIcon from '../common/BaseIcon.vue'

const email = link('Email')
</script>

<template>
  <footer id="contact">
    <div class="wrap end">
      <div>
        <h2>Contact</h2>
        <a class="mail" :href="email">{{ email.replace('mailto:', '') }} <BaseIcon name="arrow" /></a>
      </div>
      <div class="social">
        <span class="city"><BaseIcon name="pin" /> {{ profile.location }}</span>
        <a v-for="name in ['GitHub', 'LinkedIn', 'ORCID']" :key="name" :href="link(name)">{{ name }} <BaseIcon name="arrow" /></a>
      </div>
    </div>
    <div class="wrap bottom">
      <span>© 2026 {{ profile.name }}</span>
      <a href="#top">Back to top ↑</a>
    </div>
  </footer>
</template>

<style scoped>
footer{border-top:1px solid var(--line);background:linear-gradient(90deg,#121315 38%,#121315e0 70%,#12131557),url(@/assets/patterns/wave-black.svg) center/cover;color:white}
.end{padding-block:86px;display:grid;grid-template-columns:64% 36%}
.mail,.city,.bottom{display:flex;align-items:center}
.mail,.city{gap:9px}
.mail{margin-top:30px;font-size:clamp(20px,2.1vw,30px);width:fit-content}
.social{display:grid;gap:12px;align-content:center;justify-items:start;font-weight:600;font-size:19px}
.social a svg{width:17px;height:17px}
.city{font-size:16px;margin-bottom:5px}
.social a:hover,.mail:hover,.bottom a:hover{text-decoration:underline;text-underline-offset:5px}
.bottom{justify-content:space-between;padding:25px 0;border-top:1px solid #fff4;font-size:14px}
.bottom a{background:#121315;padding:6px 9px;border-radius:4px}
@media(max-width:760px){
 footer{background-position:left center,right center}
 .end{grid-template-columns:100%;gap:40px;padding-block:59px}
 .end h2{font-size:clamp(32px,8.9vw,52px)}
 .bottom{font-size:12px}
 .social{font-size:17px}
}
</style>
