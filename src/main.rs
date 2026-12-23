use maud::{DOCTYPE, Markup, html};
use serde_json::Value;
use std::{fs, io, path::Path};
mod art;

fn load(file: &str) -> Value {
    let path = format!("public/data/{file}.json");
    serde_json::from_slice(&fs::read(&path).expect(&path)).expect(&path)
}
fn str_at<'a>(v: &'a Value, field: &str) -> &'a str {
    v[field]
        .as_str()
        .unwrap_or_else(|| panic!("Expected text in {field}: {v}"))
}
fn list(v: &Value) -> &[Value] {
    v.as_array().expect("Expected a list")
}
fn find<'a>(rows: &'a Value, key: &str, prefix: &str) -> &'a Value {
    list(rows)
        .iter()
        .find(|item| str_at(item, key).starts_with(prefix))
        .unwrap_or_else(|| panic!("Unknown {key}: {prefix}"))
}
struct Site {
    hero: Value,
    data: Value,
    papers: Value,
    jobs: Value,
    projects: Value,
    skills: Value,
}
impl Site {
    fn new() -> Self {
        Self {
            hero: load("hero"),
            data: load("showcase"),
            papers: load("publications"),
            jobs: load("experience"),
            projects: load("projects"),
            skills: load("skills"),
        }
    }
    fn link(&self, label: &str) -> &str {
        str_at(find(&self.hero["links"], "label", label), "url")
    }
    fn page(&self, title: &str, desc: &str, content: Markup) -> Markup {
        html! {(DOCTYPE) html lang="en" {
           head {
            meta charset="utf-8";meta name="viewport" content="width=device-width,initial-scale=1";
            title {(title)}
            meta name="description" content=(desc);
            meta property="og:title" content=(title);
            meta property="og:description" content=(desc);
            link rel="icon" href="/favicon.svg";
            link rel="preload" href="/assets/fonts/ibm-plex-sans-latin-wght-normal.woff2" as="font" type="font/woff2" crossorigin;
            link rel="stylesheet" href="/assets/site.css";
            script type="module" src="/assets/app.js" {}
           }
           body id="top" {
            a.skip href="#main" {"Skip to content"}
            header {div.wrap.bar {
             a.wordmark href="/" {img src="/favicon.svg" width="31" height="31" alt="";"M. Rifqi Dzaky Azhad"}
             nav aria-label="Main" { @for (id,label) in [("work","Work"),("research","Research"),("experience","Experience"),("awards","Awards")] { a href=(format!("/#{id}")) {(label)} } }
             a.get href="#contact" {"Get in touch" (art::arrow())}
            }}
            main id="main" class="wrap" {(content)}
            footer id="contact" { div.wrap.end {
              div {h2{"Looking forward to" br; "working with you"} a.mail href=(self.link("Email")){(self.link("Email").trim_start_matches("mailto:")) (art::arrow())}}
              div.social {span.city{(art::pin()) (str_at(&self.data,"location"))}  @for name in ["GitHub","LinkedIn","ORCID"] { a href=(self.link(name)){(name) (art::arrow())} } }
            } div.wrap.bottom {span {"© 2026 " (str_at(&self.hero,"name"))} a href="#top" {"Back to top ↑"} } }
           }
        }}
    }
    fn home(&self, has_portfolio: bool) -> Markup {
        let intro = str_at(&self.data, "intro");
        let focus = str_at(&self.data, "focus");
        self.page(&format!("M. Rifqi Dzaky Azhad | {focus}"),intro,html!{
       section.hero #about {
        div.intro{
          h1{"M. Rifqi" br; "Dzaky Azhad"}
          div.location {(focus.replace("Computer Vision","Computer Vision").replace("Medical Imaging","Medical Imaging"))}
          p {(intro)}
          div.actions{
           @if has_portfolio {a.primary href="/assets/portfolio.pdf" download="M-Rifqi-Dzaky-Azhad-Portfolio.pdf"{(art::download()) "Download portfolio"}}
           a.secondary href=(self.link("GitHub")){(art::github()) "GitHub" (art::arrow())}
          }
        }
        div.portrait {img.person alt="M. Rifqi Dzaky Azhad" src="/assets/images/portrait.webp" fetchpriority="high"; }
       }
       section.works #work {
        div.section-head{ h2 #projects{"Selected work"}
         fieldset.filters {legend.sr{"Filter projects"}
          @for name in ["All","Research","Engineering"] {
            label{input type="radio" name="filter" value=(name) checked[name=="All"];span{(name)}}
          }
         }
        }
        div.gallery {
         @for item in list(&self.data["work"]){
          a.project data-kind=(str_at(item,"kind")) href=(project_url(item)) {
            @if let Some(banner)=item["banner"].as_str(){
             h3{img src=(format!("/assets/images/{banner}.png")) alt=(str_at(item,"title")) width="1440" height="360";}
             div.caption {p{(str_at(item,"summary"))} (art::arrow())}
            }@else{
            (figure(item))
            div.item-head{ h3{(str_at(item,"title"))} (art::arrow()) }
            p{(str_at(item,"summary"))}
            }
          }
         }
        }
        details.archive {
         summary {"More projects"}
         @for item in self.other_projects() {
          a href=(project_url(item)){(str_at(item,"title")) (art::arrow())}
         }
        }
       }
       section.band #research{
        div.section-head{h2 #publications{"Research"} a.more href=(self.link("ORCID")){"ORCID" (art::arrow())}}
        @for area in areas(&self.data["papers"]) {
         div.area { h3{(area)} div {
         @for row in list(&self.data["papers"]).iter().filter(|x|x["area"]==area){
           @let paper=find(&self.papers,"title",str_at(row,"prefix"));
           @let url=row["url"].as_str().or(paper["link"].as_str()).map(String::from)
            .or_else(||row["study"].as_str().map(|id|format!("/projects/{id}/")));
           article.paper id=[row["project"].as_str()]{
            div.meta{(str_at(row,"venue"))" "(paper["year"].as_u64().unwrap())}
            h4{ @if let Some(link)=url {a href=(link){(str_at(paper,"title"))" "(art::arrow())}}@else{(str_at(paper,"title"))}}
            p{(str_at(row,"about"))}
            p.credit{(str_at(row,"credit"))}
           }
         }
         }}
        }
       }
       section.band #experience{
        h2{"Experience"}
        @for job in list(&self.data["experience"]){
         @let role=job["prefix"].as_str().map_or(job,|prefix|find(&self.jobs,"role",prefix));
         article.job{
          div.meta{(str_at(role,"period").replace(" – "," to "))}
          div{h3{(str_at(role,"role"))}strong{(str_at(job,"place"))}}
          p{(str_at(job,"contribution"))}
         }
        }
        div.job.education{div.meta{"Education"}div{h3{"Telkom University"}strong{"Bachelor of Informatics"}}p{(str_at(&self.data,"education"))}}
        details.archive {
          summary {"Certifications"}
          @for cert in list(&find(&self.skills,"category","Certifications")["items"]) {
             p{(cert.as_str().unwrap())}
          }
          a href=(self.link("Certificates")){"View certificates" (art::arrow())}
        }
       }
       section.tools #skills aria-label="Tools" {
        @for (logo,name) in [("python.png","Python"),("rust.svg","Rust"),("cpp.svg","C++"),("go.svg","Go"),("git.svg","Git"),("torch.svg","PyTorch"),("tf.svg","TensorFlow"),("opencv.svg","OpenCV"),("docker.svg","Docker"),("latex.svg","LaTeX")]{
          img src=(format!("/assets/tools/mark-{logo}")) alt=(name) title=(name) loading="lazy";
        }
       }
       section.band #awards{
        h2{"Awards"}
        @for award in list(&self.data["awards"]){
          article.award{
           img loading="lazy" src=(image(str_at(award,"image"))) alt=(format!("{} team",str_at(award,"name")));
           div{h3{(str_at(award,"name"))" "(str_at(award,"year"))}strong{(str_at(award,"prize"))}}
           p{(str_at(award,"description"))}
          }
        }
       }
    })
    }
    fn other_projects(&self) -> impl Iterator<Item = &Value> {
        list(&self.projects).iter().filter(|p| {
            !list(&self.data["work"]).iter().any(|w| w["id"] == p["id"])
        })
    }
    fn archive_page(&self, item: &Value) -> Markup {
        let title = str_at(item,"title");
        let summary = str_at(item,"summary");
        self.page(&format!("{title} | M. Rifqi Dzaky Azhad"),summary,html!{
          article.detail {
            a.back href="/#work"{"← Selected work"}
            @if let Some(period)=item["period"].as_str(){div.meta{(period)}}
            h1{(title)}p.lead{(summary)}
            div.story {
             @for line in list(&item["highlights"]){p{(line.as_str().unwrap())}}
             div.actions{
              @if let Some(row)=list(&self.data["papers"]).iter().find(|r|r["project"]==item["id"]){
                @let paper=find(&self.papers,"title",str_at(row,"prefix"));
                @if let Some(link)=paper["link"].as_str(){
                  a.primary href=(link){"Read the paper" (art::arrow())}
                }@else{a.primary href=(format!("/#{}",str_at(item,"id"))){"Related research" (art::arrow())}}
              }
              @if let Some(link)=item["links"]["github"].as_str().filter(|url|*url!=self.link("GitHub")){
               a.secondary href=(link){(art::github()) "Source code" (art::arrow())}
              }
             }
            }
          }
        })
    }
    fn project(&self, index: usize) -> Markup {
        let items = list(&self.data["work"]);
        let item = &items[index];
        let next = &items[(index + 1) % items.len()];
        let title = str_at(item, "title");
        let prefix = str_at(item, "paper");
        let repo = item["github"].as_str().or_else(||list(&self.projects)
            .iter()
            .find(|x| x["id"] == item["id"])
            .and_then(|p| p["links"]["github"].as_str()));
        self.page(&format!("{title} | M. Rifqi Dzaky Azhad"),str_at(item,"summary"),html!{
     article.detail{
      a.back href="/#work"{"← Selected work"}
      div.meta{(str_at(item,"field"))" / "(str_at(item,"year"))}
      h1{(title)}p.lead{(str_at(item,"summary"))}
      (figure(item))
      div.story{p{(str_at(item,"context"))}p{(str_at(item,"result"))}
        div.actions{
         @if !prefix.is_empty(){
           @let row=find(&self.data["papers"],"prefix",prefix);
           @let paper=find(&self.papers,"title",prefix);
           @if let Some(link)=row["url"].as_str().or(paper["link"].as_str()){
            a.primary href=(link){"Read the paper" (art::arrow())}
           }
         }
         @if let Some(link)=item["dataset"].as_str(){a.secondary href=(link){"Study data" (art::arrow())}}
         @if item["id"]=="bird-sound"{a.secondary href="/projects/nusa-aves/"{"NUSA Aves" (art::arrow())}}
         @if let Some(link)=repo {a.secondary href=(link){(art::github()) "Source code" (art::arrow())}}
        }
      }
      @if !str_at(item,"second").is_empty() && item["image"]!="fatigue"{
       img.support src=(image(str_at(item,"second"))) alt=(str_at(item,"caption")) loading="lazy";
      }
      a.next href=(project_url(next)) {span{"Next project"}strong{(str_at(next,"title"))" →"}}
     }
    })
    }
}

/// Research areas in the order their papers appear.
fn areas(papers: &Value) -> Vec<&str> {
    let mut areas: Vec<&str> = list(papers).iter().map(|x| str_at(x, "area")).collect();
    areas.dedup();
    areas
}
fn image(name: &str) -> String {
    let ext = if name.ends_with(".png") { "" } else { ".webp" };
    format!("/assets/images/{name}{ext}")
}
fn project_url(item: &Value) -> String {
    format!("/projects/{}/", str_at(item, "id"))
}
fn figure(item: &Value) -> Markup {
    let name = str_at(item, "image");
    html! {figure class=(format!("frame {}",name.trim_end_matches(".png"))) {
     img src=(image(name)) alt=(str_at(item,"alt")) loading="lazy";
     @if name=="fatigue"{img src=(image("closed")) alt=(str_at(item,"caption")) loading="lazy";}
    }}
}
fn write_page(dir: &Path, html: Markup) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    fs::write(dir.join("index.html"), html.into_string())
}
fn copy(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let site = Site::new();
    let out = Path::new("dist");
    assert!(!out.is_symlink(), "Use a local output folder");
    let portfolio = [
        Path::new("assets/portfolio.pdf"),
        Path::new("../../portofolio/documents/portofolio/rifqi-portofolio-261215.pdf"),
    ]
    .into_iter()
    .find(|file| file.is_file());
    let download = out.join("assets/portfolio.pdf");
    fs::create_dir_all(out.join("assets"))?;
    if let Some(file) = portfolio {
        fs::copy(file, &download)?;
    } else if download.is_file() {
        fs::remove_file(download)?;
    }
    write_page(out, site.home(portfolio.is_some()))?;
    for (i, p) in list(&site.data["work"]).iter().enumerate() {
        write_page(
            &out.join(project_url(p).trim_start_matches('/')),
            site.project(i),
        )?;
    }
    // Preserve project URLs shared from the previous site.
    for entry in site.other_projects() {
        write_page(&out.join("projects").join(str_at(entry,"id")),site.archive_page(entry))?;
    }
    copy(Path::new("assets"), &out.join("assets"))?;
    fs::copy("public/favicon.svg", out.join("assets/logo.svg"))?;
    for f in ["favicon.svg", "robots.txt"] {
        fs::copy(Path::new("public").join(f), out.join(f))?;
    }
    Ok(())
}
