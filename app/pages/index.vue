<template>
  <div>
    <NavBar />
    <main>
      <HeroSection />
      <AboutSection />
      <ProjectsSection />
      <ExperienceSection />
      <PublicationsSection />
      <SkillsSection />
      <ContactSection />
    </main>
    <footer class="footer">
      <div class="container">
        <p>&copy; {{ new Date().getFullYear() }} M. Rifqi Dzaky Azhad. All rights reserved.</p>
      </div>
    </footer>
  </div>
</template>

<style scoped>
.footer {
  background: var(--white);
  border-top: 4px solid var(--black);
  padding: 1.4rem 0;
  font-size: 0.85rem;
  color: var(--ink-soft);
}
</style>
