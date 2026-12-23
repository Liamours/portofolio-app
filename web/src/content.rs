//! The JSON written by `document_builder/sync.js`, joined into what the pages show.
use serde::{Deserialize, de::DeserializeOwned};

#[derive(Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

#[derive(Deserialize)]
struct Hero {
    links: Vec<Link>,
}

#[derive(Deserialize)]
pub struct Work {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub field: String,
    pub year: String,
    pub image: String,
    pub summary: String,
    pub context: String,
    pub result: String,
    pub second: String,
    pub paper: String,
    /// Wide illustration that carries the title, for the featured studies.
    pub banner: Option<String>,
    pub dataset: Option<String>,
    pub github: Option<String>,
    #[serde(skip)]
    pub paper_url: Option<String>,
}

#[derive(Deserialize)]
pub struct Paper {
    pub area: String,
    pub prefix: String,
    pub venue: String,
    pub credit: String,
    pub about: String,
    pub url: Option<String>,
    /// The page of this site about the study, for a paper without a link.
    pub study: Option<String>,
    /// The earlier project this paper came from.
    pub project: Option<String>,
    #[serde(skip)]
    pub title: String,
    #[serde(skip)]
    pub year: u32,
}

#[derive(Deserialize)]
pub struct Job {
    #[serde(default)]
    prefix: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub period: String,
    pub place: String,
    pub contribution: String,
}

#[derive(Deserialize)]
pub struct Award {
    pub name: String,
    pub year: String,
    pub prize: String,
    pub image: String,
    pub description: String,
}

#[derive(Deserialize)]
pub struct Content {
    pub focus: String,
    pub intro: String,
    pub location: String,
    pub education: String,
    pub work: Vec<Work>,
    pub papers: Vec<Paper>,
    #[serde(rename = "experience")]
    pub jobs: Vec<Job>,
    pub awards: Vec<Award>,
    #[serde(skip)]
    pub links: Vec<Link>,
    /// Projects outside the selected work.
    #[serde(skip)]
    pub archive: Vec<Project>,
    #[serde(skip)]
    pub certificates: Vec<String>,
}

#[derive(Deserialize)]
struct Publication {
    title: String,
    year: u32,
    link: Option<String>,
}

#[derive(Deserialize)]
struct Role {
    role: String,
    period: String,
}

#[derive(Deserialize)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub period: Option<String>,
    pub summary: String,
    #[serde(default)]
    pub highlights: Vec<String>,
    #[serde(default)]
    pub links: ProjectLinks,
}

#[derive(Default, Deserialize)]
pub struct ProjectLinks {
    pub github: Option<String>,
}

#[derive(Deserialize)]
struct Skills {
    category: String,
    items: Vec<String>,
}

fn parse<T: DeserializeOwned>(name: &str, json: &str) -> T {
    serde_json::from_str(json).unwrap_or_else(|error| panic!("{name}: {error}"))
}

impl Content {
    pub fn load() -> Self {
        let mut content: Content =
            parse("showcase", include_str!("../../public/data/showcase.json"));
        let hero: Hero = parse("hero", include_str!("../../public/data/hero.json"));
        let publications: Vec<Publication> = parse(
            "publications",
            include_str!("../../public/data/publications.json"),
        );
        let roles: Vec<Role> = parse(
            "experience",
            include_str!("../../public/data/experience.json"),
        );
        let projects: Vec<Project> =
            parse("projects", include_str!("../../public/data/projects.json"));

        let skills: Vec<Skills> = parse("skills", include_str!("../../public/data/skills.json"));

        content.links = hero.links;
        content.certificates = skills
            .into_iter()
            .find(|group| group.category == "Certifications")
            .expect("a list of certifications")
            .items;
        for paper in &mut content.papers {
            let publication = publications
                .iter()
                .find(|row| row.title.starts_with(&paper.prefix))
                .unwrap_or_else(|| panic!("Unknown paper: {}", paper.prefix));
            paper.title = publication.title.clone();
            paper.year = publication.year;
            paper.url = paper.url.take().or_else(|| publication.link.clone());
        }
        for job in content.jobs.iter_mut().filter(|job| job.role.is_empty()) {
            let role = roles
                .iter()
                .find(|row| row.role.starts_with(&job.prefix))
                .unwrap_or_else(|| panic!("Unknown role: {}", job.prefix));
            job.role = role.role.clone();
            job.period = role.period.clone();
        }
        for job in &mut content.jobs {
            job.period = job.period.replace(" – ", " to ");
        }
        for work in &mut content.work {
            work.paper_url = content
                .papers
                .iter()
                .find(|paper| paper.prefix == work.paper)
                .and_then(|paper| paper.url.clone());
            work.github = work.github.take().or_else(|| {
                projects
                    .iter()
                    .find(|project| project.id == work.id)
                    .and_then(|project| project.links.github.clone())
            });
        }
        let profile = content.link("GitHub").to_string();
        content.archive = projects
            .into_iter()
            .filter(|project| content.work.iter().all(|work| work.id != project.id))
            .map(|mut project| {
                project.links.github = project.links.github.filter(|url| *url != profile);
                project
            })
            .collect();
        content
    }

    pub fn link(&self, label: &str) -> &str {
        &self
            .links
            .iter()
            .find(|link| link.label.starts_with(label))
            .unwrap_or_else(|| panic!("Unknown link: {label}"))
            .url
    }
}

impl Job {
    pub fn new(role: &str, period: &str, place: &str, contribution: &str) -> Self {
        Self {
            prefix: String::new(),
            role: role.into(),
            period: period.into(),
            place: place.into(),
            contribution: contribution.into(),
        }
    }
}
