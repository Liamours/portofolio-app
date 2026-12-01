<template>
  <div>
    <NavBar />
    <main>
      <HeroSection />
      <AboutSection />
      <MarqueeBand />
      <ProjectsSection />
      <ExperienceSection />
      <PublicationsSection />
      <SkillsSection />
      <ContactSection />
    </main>
    <footer class="footer">
      <p>&copy; {{ new Date().getFullYear() }} M. Rifqi Dzaky Azhad</p>
    </footer>
  </div>
</template>

<style scoped>
.footer {
  background: var(--ink);
  color: #b9cfd1;
  text-align: center;
  padding: 1.6rem 1rem;
  font-size: 0.85rem;
}
</style>
