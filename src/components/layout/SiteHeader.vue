<script setup>
import navigation from '@config/navigation.js'
import profile from '@/profile.js'
import BaseIcon from '../common/BaseIcon.vue'
import ModeButton from './ModeButton.vue'
</script>

<template>
  <header>
    <div class="wrap bar">
      <RouterLink class="wordmark" to="/">
        <img class="on-light" src="/favicon.svg" width="31" height="31" alt="">
        <img class="on-dark" src="/images/logo-dark.svg" width="31" height="31" alt="">
        {{ profile.name }}
      </RouterLink>
      <nav aria-label="Main">
        <RouterLink v-for="{ id, label } in navigation" :key="id" :to="`/#${id}`">{{ label }}</RouterLink>
        <a class="contact" href="#contact">Contact</a>
      </nav>
      <a class="get" href="#contact">Contact <BaseIcon name="arrow" /></a>
      <ModeButton />
    </div>
  </header>
</template>

<style scoped>
header{border-bottom:1px solid var(--line)}
.bar,nav,.wordmark,.get{display:flex;align-items:center}
.bar{justify-content:space-between;min-height:80px;gap:25px;font-size:16px;font-weight:550;letter-spacing:-.02em}
.wordmark{font:700 21px Arial,sans-serif;letter-spacing:-.05em;gap:10px}
nav{gap:clamp(20px,3vw,50px)}
nav,.get{margin-left:auto}
.get{gap:9px;font-weight:650}
.get svg{width:17px;height:17px}
.contact{display:none}
nav a:hover,.get:hover{color:var(--teal);text-decoration:underline;text-underline-offset:5px}
@media(max-width:950px){
 .bar{gap:16px;font-size:15px}
 nav{gap:18px}
 .wordmark{white-space:nowrap}
 .get{display:none}
 .contact{display:block}
}
@media(max-width:760px){
 .bar{flex-wrap:wrap;padding:16px 0;row-gap:18px}
 nav{order:3;width:100%;justify-content:space-between;gap:8px;font-size:14px}
 .wordmark{font-size:19px}
 .wordmark img{width:26px;height:26px}
}
@media(max-width:390px){
 nav{font-size:13px}
}
</style>
