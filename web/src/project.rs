use gpui::{prelude::*, *};

use crate::{Portfolio, Section, home::figure, project_path, ui::*};

fn external(id: &'static str, text: &'static str, url: &str, filled: bool) -> Stateful<Div> {
    let color = if filled { WHITE } else { INK };
    url_button(id, url, filled)
        .when(id == "code", |d| d.child(icon("github", 20., color)))
        .child(text)
        .child(icon("arrow", 17., color))
}

/// The text column of a project page.
fn story(screen: Screen) -> Div {
    div()
        .w_full()
        .max_w(px(740.))
        .mx_auto()
        .my(screen.scale(33., 4., 55.))
        .flex()
        .flex_col()
        .gap(px(20.))
}

fn actions() -> Div {
    div().flex().flex_wrap().gap(px(14.))
}

impl Portfolio {
    /// One of the selected projects.
    pub fn project(&self, index: usize, screen: Screen, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let work = &self.content.work[index];
        let next = &self.content.work[(index + 1) % self.content.work.len()];
        let next_path = project_path(&next.id);
        let detail = format!("{} / {}", work.field, work.year);
        let page = self
            .title(detail, &work.title, &work.summary, screen, cx)
            .child(figure(work, screen.content().min(980.)))
            .child(
                story(screen)
                    .child(paragraph(work.context.clone(), 20.))
                    .child(paragraph(work.result.clone(), 20.))
                    .child(
                        actions()
                            .children(
                                (work.paper_url.as_ref())
                                    .map(|url| external("read", "Read the paper", url, true)),
                            )
                            .children(
                                (work.github.as_ref())
                                    .map(|url| external("code", "Source code", url, false)),
                            )
                            .children(
                                (work.dataset.as_ref())
                                    .map(|url| external("data", "Study data", url, false)),
                            )
                            .when(work.id == "bird-sound", |d| {
                                d.child(
                                    button("aves", false)
                                        .child("NUSA Aves")
                                        .child(icon("arrow", 17., INK))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.go(&project_path("nusa-aves"), cx)
                                        })),
                                )
                            }),
                    ),
            )
            // The fatigue figure already shows both of its images.
            .when(!work.second.is_empty() && work.image != "fatigue", |d| {
                d.child(
                    div().flex().justify_center().child(
                        picture(&work.second)
                            .max_w_full()
                            .max_h(px(670.))
                            .object_fit(ObjectFit::Contain),
                    ),
                )
            })
            .child(
                div()
                    .id("next")
                    .mt(px(70.))
                    .py(px(28.))
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .flex()
                    .justify_between()
                    .gap(px(24.))
                    .cursor_pointer()
                    .hover(|style| style.text_color(rgb(TEAL)).underline())
                    .child("Next project")
                    .child(
                        div()
                            .text_size(px(20.))
                            .font_weight(FontWeight::BOLD)
                            .flex()
                            .items_center()
                            .gap(px(9.))
                            .child(next.title.clone())
                            .child(icon("arrow", 20., TEAL)),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.go(&next_path, cx))),
            );
        self.with_footer(page, screen, cx)
    }

    /// A project outside the selected work.
    pub fn archive(&self, index: usize, screen: Screen, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let project = &self.content.archive[index];
        let paper = (self.content.papers.iter())
            .find(|paper| paper.project.as_ref() == Some(&project.id))
            .and_then(|paper| paper.url.as_ref());
        let page = self
            .title(
                project.period.clone().unwrap_or_default(),
                &project.title,
                &project.summary,
                screen,
                cx,
            )
            .child(
                story(screen)
                    .children((project.highlights.iter()).map(|line| paragraph(line.clone(), 20.)))
                    .child(
                        actions()
                            .children(
                                paper.map(|url| external("read", "Read the paper", url, true)),
                            )
                            .children(
                                (project.links.github.as_ref())
                                    .map(|url| external("code", "Source code", url, false)),
                            ),
                    ),
            );
        self.with_footer(page, screen, cx)
    }

    fn title(
        &self,
        detail: String,
        title: &str,
        summary: &str,
        screen: Screen,
        cx: &Context<Self>,
    ) -> Div {
        // Long titles of earlier projects need a smaller size to fit a phone.
        let size = if title.len() > 34 {
            screen.scale(31., 4., 58.)
        } else {
            screen.scale(40., 5.6, 84.)
        };
        div()
            .w(px(screen.content().min(980.)))
            .mx_auto()
            .child(
                div()
                    .id("back")
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .child("Back to selected work")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.go("/", cx);
                        this.scroll_to(Section::Work);
                    })),
            )
            .child(label(detail).mt(px(52.)))
            .child(heading(title.to_string(), size).mt(px(16.)).mb(px(22.)))
            .child(paragraph(summary.to_string(), if screen.wide { 26. } else { 21. }).mb(px(40.)))
    }

    fn with_footer(&self, page: Div, screen: Screen, cx: &mut Context<Self>) -> Vec<AnyElement> {
        vec![
            div()
                .w_full()
                .py(screen.scale(30., 3.4, 44.))
                .child(page)
                .into_any_element(),
            self.contact(screen, cx).into_any_element(),
        ]
    }
}
