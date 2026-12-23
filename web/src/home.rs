use gpui::{prelude::*, *};

use crate::{
    Kind, Portfolio, Section,
    content::{Award, Job, Paper, Work},
    project_path,
    ui::*,
};

const TOOLS: [&str; 10] = [
    "python.png",
    "rust.svg",
    "cpp.svg",
    "go.svg",
    "git.svg",
    "torch.svg",
    "tf.svg",
    "opencv.svg",
    "docker.svg",
    "latex.svg",
];

impl Portfolio {
    /// One child per `Section`, in the same order, so the menu can scroll to it.
    pub fn home(&self, screen: Screen, cx: &mut Context<Self>) -> Vec<AnyElement> {
        vec![
            self.hero(screen).into_any_element(),
            self.work(screen, cx).into_any_element(),
            self.research(screen, cx).into_any_element(),
            self.experience(screen, cx).into_any_element(),
            self.awards(screen).into_any_element(),
            self.contact(screen, cx).into_any_element(),
        ]
    }

    fn hero(&self, screen: Screen) -> impl IntoElement {
        let content = &self.content;
        let intro = div()
            .relative()
            .min_w_0()
            .when(screen.wide, |d| d.w(relative(0.555)).flex_none())
            .pl(screen.margin())
            .pr(px(24.))
            .py(screen.scale(38., 5., 76.))
            .text_color(rgb(WHITE))
            .child(
                heading("M. Rifqi", screen.scale(47., 6.8, 102.))
                    .line_height(relative(1.))
                    .text_color(rgb(WHITE))
                    .child("Dzaky Azhad"),
            )
            .child(
                div()
                    .mt(px(20.))
                    .text_size(screen.scale(14., 1.75, 26.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(content.focus.clone()),
            )
            .child(
                paragraph(content.intro.clone(), if screen.wide { 20. } else { 18. })
                    .text_color(rgb(WHITE))
                    .max_w(px(560.))
                    .mt(px(20.)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(14.))
                    .mt(px(32.))
                    .child(
                        url_button("portfolio", "/assets/portfolio.pdf", true)
                            .bg(rgb(WHITE))
                            .text_color(rgb(INK))
                            .hover(|style| style.bg(rgb(0xb9ede3)))
                            .child(icon("download", 20., INK))
                            .child("Download portfolio"),
                    )
                    .child(
                        url_button("github", content.link("GitHub"), false)
                            .hover(|style| style.bg(rgba(0xffffff20)))
                            .child(icon("github", 20., WHITE))
                            .child("GitHub")
                            .child(icon("arrow", 17., WHITE)),
                    ),
            );
        let portrait = div()
            .relative()
            .overflow_hidden()
            .map(|d| {
                if screen.wide {
                    d.flex_1()
                } else {
                    d.w_full().h(screen.scale(245., 71., 480.))
                }
            })
            .child(
                picture("cover-wave.svg")
                    .absolute()
                    .right_0()
                    .top_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_end()
                    .justify_center()
                    .child(
                        picture("portrait")
                            .h(relative(0.9))
                            .max_w_full()
                            .object_fit(ObjectFit::Contain),
                    ),
            );
        div()
            .w_full()
            .flex()
            .when(!screen.wide, |d| d.flex_col())
            .bg(linear_gradient(
                if screen.wide { 103. } else { 180. },
                linear_color_stop(rgb(0x101415), 0.33),
                linear_color_stop(rgb(0x17685f), 1.),
            ))
            .child(intro)
            .child(portrait)
    }

    fn work(&self, screen: Screen, cx: &mut Context<Self>) -> impl IntoElement {
        let filters = [None, Some(Kind::Research), Some(Kind::Engineering)].map(|kind| {
            let selected = self.filter == kind;
            let name = kind.map_or("All", Kind::name);
            div()
                .id(name)
                .px(px(17.))
                .py(px(8.))
                .rounded_full()
                .cursor_pointer()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .map(|d| {
                    if selected {
                        d.bg(rgb(INK)).text_color(rgb(WHITE))
                    } else {
                        d.hover(|style| style.bg(rgb(0xeef4f1)))
                    }
                })
                .child(name)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.filter = kind;
                    cx.notify();
                }))
        });
        let shown: Vec<usize> = (0..self.content.work.len())
            .filter(|&i| {
                self.filter
                    .is_none_or(|kind| self.content.work[i].kind == kind.name())
            })
            .collect();
        let cards = shown.into_iter().map(|index| {
            let work = &self.content.work[index];
            let path = project_path(&work.id);
            let card = div()
                .id(("work", index))
                .group("card")
                .min_w_0()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.go(&path, cx)));
            if let Some(banner) = &work.banner {
                let width = screen.content() * if screen.wide { 0.62 } else { 1. };
                return card
                    .col_span_full()
                    .flex()
                    .map(|d| {
                        if screen.wide {
                            d.items_center().gap(relative(0.04))
                        } else {
                            d.flex_col().gap(px(14.))
                        }
                    })
                    .child(
                        picture(&format!("{banner}.png"))
                            .flex_none()
                            .w(px(width))
                            .h(px(width / 4.))
                            .rounded(px(4.)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap(px(14.))
                            .child(
                                paragraph(
                                    work.summary.clone(),
                                    if screen.wide { 21. } else { 18. },
                                )
                                .min_w_0()
                                .text_color(rgb(INK))
                                .group_hover("card", |style| style.underline()),
                            )
                            .child(icon("arrow", 24., TEAL)),
                    );
            }
            card.child(figure(
                work,
                if screen.wide {
                    (screen.content() - 34.) / 2.
                } else {
                    screen.content()
                },
            ))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .gap(px(16.))
                    .mt(px(20.))
                    .mb(px(8.))
                    .child(
                        heading(work.title.clone(), screen.scale(24., 2., 32.))
                            .min_w_0()
                            .group_hover("card", |style| style.text_color(rgb(TEAL))),
                    )
                    .child(icon("arrow", 24., TEAL)),
            )
            .child(paragraph(work.summary.clone(), 17.).max_w(px(500.)))
        });
        screen
            .band()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_between()
                    .items_center()
                    .gap(px(20.))
                    .mb(px(36.))
                    .child(heading("Selected work", screen.scale(40., 4.2, 67.)))
                    .child(div().flex().gap(px(4.)).children(filters)),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(if screen.wide { 2 } else { 1 })
                    .gap_x(px(34.))
                    .gap_y(px(46.))
                    .children(cards),
            )
            .child(
                disclosure("More projects", self.more_projects)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.more_projects = !this.more_projects;
                        cx.notify();
                    }))
                    .mt(px(44.)),
            )
            .when(self.more_projects, |d| {
                d.children(
                    self.content
                        .archive
                        .iter()
                        .enumerate()
                        .map(|(index, project)| {
                            let path = project_path(&project.id);
                            div()
                                .id(("archive", index))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(24.))
                                .py(px(16.))
                                .border_t_1()
                                .border_color(rgb(LINE))
                                .text_size(px(18.))
                                .cursor_pointer()
                                .hover(|style| style.underline())
                                .child(div().min_w_0().child(project.title.clone()))
                                .child(icon("arrow", 20., TEAL))
                                .on_click(cx.listener(move |this, _, _, cx| this.go(&path, cx)))
                        }),
                )
            })
    }

    fn research(&self, screen: Screen, cx: &mut Context<Self>) -> impl IntoElement {
        let mut areas: Vec<(&str, Vec<(usize, &Paper)>)> = Vec::new();
        for (index, paper) in self.content.papers.iter().enumerate() {
            match areas.last_mut() {
                Some((area, papers)) if *area == paper.area => papers.push((index, paper)),
                _ => areas.push((&paper.area, vec![(index, paper)])),
            }
        }
        screen
            .band()
            .bg(rgb(PAPER))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .mb(px(36.))
                    .child(heading("Research", screen.scale(40., 4.2, 67.)))
                    .child(
                        link("orcid", self.content.link("ORCID"))
                            .text_color(rgb(TEAL))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("ORCID")
                            .child(icon("arrow", 17., TEAL)),
                    ),
            )
            .children(areas.into_iter().map(|(area, papers)| {
                screen
                    .row()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .py(px(34.))
                    .child(
                        screen.column(30.).child(
                            heading(area.to_string(), screen.scale(27., 2.6, 42.))
                                .text_color(rgb(TEAL)),
                        ),
                    )
                    .child(
                        screen.column(70.).flex().flex_col().gap(px(34.)).children(
                            papers
                                .into_iter()
                                .map(|(index, paper)| self.paper_row(index, paper, cx)),
                        ),
                    )
            }))
    }

    fn paper_row(&self, index: usize, paper: &Paper, cx: &Context<Self>) -> Div {
        let title = heading(paper.title.clone(), px(22.))
            .line_height(relative(1.28))
            .max_w(px(760.))
            .min_w_0();
        let row = match (&paper.url, &paper.study) {
            (Some(url), _) => link(("paper", index), url),
            (None, Some(study)) => {
                let path = project_path(study);
                div()
                    .id(("paper", index))
                    .flex()
                    .gap(px(9.))
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .on_click(cx.listener(move |this, _, _, cx| this.go(&path, cx)))
            }
            (None, None) => div().id(("paper", index)).flex(),
        };
        div()
            .child(label(format!("{} {}", paper.venue, paper.year)))
            .child(
                row.items_start()
                    .my(px(8.))
                    .child(title)
                    .when(paper.url.is_some() || paper.study.is_some(), |d| {
                        d.child(icon("arrow", 18., TEAL).mt(px(6.)))
                    }),
            )
            .child(paragraph(paper.about.clone(), 17.).max_w(px(700.)))
            .child(
                paragraph(paper.credit.clone(), 15.)
                    .mt(px(6.))
                    .text_color(rgb(TEAL)),
            )
    }

    fn experience(&self, screen: Screen, cx: &mut Context<Self>) -> impl IntoElement {
        let education = Job::new(
            "Telkom University",
            "Education",
            "Bachelor of Informatics",
            &self.content.education,
        );
        screen
            .band()
            .child(heading("Experience", screen.scale(40., 4.2, 67.)).mb(px(36.)))
            .children(self.content.jobs.iter().map(|job| job_row(screen, job)))
            .child(job_row(screen, &education).bg(rgb(0xeff6f3)).px(px(20.)))
            .child(
                disclosure("Certifications", self.certifications)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.certifications = !this.certifications;
                        cx.notify();
                    }))
                    .mt(px(44.)),
            )
            .when(self.certifications, |d| {
                d.children(
                    self.content
                        .certificates
                        .iter()
                        .map(|name| paragraph(name.clone(), 17.).mb(px(14.))),
                )
                .child(
                    link("certificates", self.content.link("Certificates"))
                        .text_color(rgb(TEAL))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("View certificates")
                        .child(icon("arrow", 17., TEAL)),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(24.))
                    .mt(px(56.))
                    .children(TOOLS.map(|file| {
                        picture(&format!("tools/mark-{file}"))
                            .h(px(36.))
                            .w(px(72.))
                            .object_fit(ObjectFit::Contain)
                    })),
            )
    }

    fn awards(&self, screen: Screen) -> impl IntoElement {
        screen
            .band()
            .child(heading("Awards", screen.scale(40., 4.2, 67.)).mb(px(36.)))
            .children(
                self.content
                    .awards
                    .iter()
                    .map(|award| award_row(screen, award)),
            )
    }

    pub fn contact(&self, screen: Screen, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        const MINT: u32 = 0x9ee1d5;
        let content = &self.content;
        let email = content.link("Email");
        div()
            .relative()
            .w_full()
            .overflow_hidden()
            .bg(rgb(INK))
            .text_color(rgb(WHITE))
            .child(
                picture("wave-black.svg")
                    .absolute()
                    .right_0()
                    .top_0()
                    .h_full()
                    .w(relative(0.6))
                    .opacity(0.55)
                    .object_fit(ObjectFit::Cover),
            )
            .child(
                div()
                    .relative()
                    .px(screen.margin())
                    .child(
                        screen
                            .row()
                            .py(screen.scale(56., 6., 86.))
                            .child(
                                screen
                                    .column(64.)
                                    .child(
                                        heading(
                                            "Looking forward to working with you",
                                            screen.scale(32., 4.2, 67.),
                                        )
                                        .max_w(screen.scale(320., 42., 660.))
                                        .text_color(rgb(WHITE)),
                                    )
                                    .child(
                                        link("email", email)
                                            .mt(px(28.))
                                            .text_size(screen.scale(19., 2.1, 30.))
                                            .text_color(rgb(MINT))
                                            .child(email.trim_start_matches("mailto:").to_string())
                                            .child(icon("arrow", 20., MINT)),
                                    ),
                            )
                            .child(
                                screen
                                    .column(36.)
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .gap(px(12.))
                                    .text_size(px(19.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(9.))
                                            .text_size(px(16.))
                                            .text_color(rgb(0xd6eeea))
                                            .child(icon("pin", 20., 0xd6eeea))
                                            .child(content.location.clone()),
                                    )
                                    .children(["GitHub", "LinkedIn", "ORCID"].map(|name| {
                                        link(("social", name.len()), content.link(name))
                                            .child(name)
                                            .child(icon("arrow", 17., WHITE))
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .py(px(24.))
                            .border_t_1()
                            .border_color(rgba(0xffffff44))
                            .text_size(px(14.))
                            .child("© 2026 M. Rifqi Dzaky Azhad")
                            .child(
                                div()
                                    .id("top")
                                    .px(px(8.))
                                    .rounded(px(4.))
                                    .bg(rgb(INK))
                                    .cursor_pointer()
                                    .hover(|style| style.underline())
                                    .child("Back to top")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.scroll_to(Section::Top);
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
    }
}

/// The project image on the background its CSS class uses.
pub fn figure(work: &Work, width: f32) -> Div {
    let height = width / 1.95;
    let framed = |name: &str, scale: f32, aspect: f32, border: u32| {
        div()
            .relative()
            .flex_none()
            .h(px(height * scale))
            .w(px(height * scale * aspect))
            .rounded(px(6.))
            .bg(rgb(border))
            .p(px(4.))
            .child(
                picture(name)
                    .size_full()
                    .rounded(px(3.))
                    .object_fit(ObjectFit::Cover),
            )
    };
    let frame = div()
        .relative()
        .w_full()
        .h(px(height))
        .overflow_hidden()
        .rounded(px(4.))
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(INK));
    let cover = |name: &str| {
        picture(name)
            .size_full()
            .rounded(px(4.))
            .object_fit(ObjectFit::Cover)
    };
    let backdrop = |name| cover(name).absolute().inset_0();
    match work.image.as_str() {
        "scan" => frame.child(picture("scan").size_full().object_fit(ObjectFit::Contain)),
        "nexus" => frame
            .bg(rgb(WHITE))
            .child(backdrop("mesh-white.svg"))
            .child(framed("nexus", 0.8, 1440. / 748., INK)),
        "telplastina" => frame
            .bg(rgb(TEAL))
            .child(backdrop("gradient.svg"))
            .child(framed("telplastina", 0.9, 1400. / 1110., INK)),
        "fatigue" => frame
            .gap(px(width * 0.06))
            .child(backdrop("squares-black.svg"))
            .children(["fatigue", "closed"].map(|name| framed(name, 0.88, 700. / 1096., WHITE))),
        "thermal.png" => {
            frame
                .child(backdrop("squares-black.svg"))
                .child(framed("thermal.png", 0.92, 1., INK))
        }
        name => frame.child(cover(name)),
    }
}

/// A heading that shows or hides the rows under it.
fn disclosure(title: &'static str, open: bool) -> Stateful<Div> {
    div()
        .id(title)
        .flex()
        .items_center()
        .justify_between()
        .py(px(20.))
        .border_t_1()
        .border_color(rgb(LINE))
        .text_size(px(22.))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(|style| style.text_color(rgb(TEAL)))
        .child(title)
        .child(if open { "−" } else { "+" })
}

fn job_row(screen: Screen, job: &Job) -> Div {
    screen
        .row()
        .border_t_1()
        .border_color(rgb(LINE))
        .py(px(30.))
        .child(
            screen
                .column(24.)
                .pr(px(16.))
                .child(label(job.period.clone())),
        )
        .child(
            screen
                .column(34.)
                .pr(px(28.))
                .child(heading(job.role.clone(), px(23.)))
                .child(label(job.place.clone()).text_size(px(16.)).mt(px(8.))),
        )
        .child(
            screen
                .column(42.)
                .child(paragraph(job.contribution.clone(), 17.)),
        )
}

fn award_row(screen: Screen, award: &Award) -> Div {
    let width = if screen.wide {
        screen.content() * 0.22
    } else {
        screen.content()
    };
    // The CCI photo is tall and the team stands below its top third.
    let lift = if award.image == "cci" { 0.37 } else { 0. };
    screen
        .row()
        .when(screen.wide, |d| d.items_center())
        .border_t_1()
        .border_color(rgb(LINE))
        .py(px(30.))
        .child(
            screen.column(26.).child(
                // Cover paints past the image's own box, so the frame clips it.
                div()
                    .w(px(width))
                    .h(px(width / 1.62))
                    .overflow_hidden()
                    .child(
                        picture(&award.image)
                            .size_full()
                            .mt(px(-width * lift))
                            .rounded(px(4.))
                            .object_fit(ObjectFit::Cover),
                    ),
            ),
        )
        .child(
            screen
                .column(32.)
                .pr(px(28.))
                .child(heading(format!("{} {}", award.name, award.year), px(23.)))
                .child(label(award.prize.clone()).text_size(px(16.)).mt(px(8.))),
        )
        .child(
            screen
                .column(42.)
                .child(paragraph(award.description.clone(), 17.)),
        )
}
