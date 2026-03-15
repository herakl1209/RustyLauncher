use iced_aw::helpers::card;
use iced_aw::{Spinner, Wrap};

use crate::{
    App, Element, InstConfPage, InstanceConfMsg, JavaMsg, JavaRam, Message,
    utils::{page_title, sub_title, sub_title_sized, themed_container, tr, trs},
};
use iced::widget::{Tooltip, button, column, container, row, scrollable, slider, text, tooltip};

impl App {
    pub(crate) fn view_instance_settings(&self) -> Element<'_, Message> {
        if self.instance_settings_popup.selected_instance.is_none() {
            // Return le classic spinner combo
            return card(
                tr("instance_settings_menu.title"),
                column![
                    Spinner::new().width(70).height(70).circle_radius(7.0),
                    tr("instance_settings_menu.waiting_instance")
                ],
            )
            .on_close(Message::InstanceConf(InstanceConfMsg::Close))
            .width(550)
            .height(250)
            .into();
        }

        let element = match self.instance_settings_popup.page {
            InstConfPage::Java => self.view_instance_settings_java(),
            InstConfPage::Logs => todo!(),
        };

        card(
            tr("instance_settings_menu.title"),
            row![
                container(Element::<Message>::from(
                    column![
                        self.create_sidebar_button(
                            trs("instance_settings_menu.java"),
                            crate::icons::coffee(),
                            Message::InstanceConf(InstanceConfMsg::Page(InstConfPage::Java))
                        ),
                        self.create_sidebar_button(
                            trs("instance_settings_menu.logs"),
                            crate::icons::script(),
                            Message::InstanceConf(InstanceConfMsg::Page(InstConfPage::Logs))
                        ),
                    ]
                    .spacing(8)
                ))
                .style(themed_container(false, 4.0))
                .padding(10)
                .width(150),
                element
            ],
        )
        .on_close(Message::InstanceConf(InstanceConfMsg::Close))
        .width(550)
        .height(250)
        .into()
    }

    pub(crate) fn view_instance_settings_java(&self) -> Element<'static, Message> {
        let Some(inst) = self.instance_settings_popup.selected_instance.as_ref() else {
            return text("What do you want from me?! No instance is selected, you shouldn't be seeing this...").into();
        };

        let (min, max) = (
            inst.settings.java_settings.min_mb,
            inst.settings.java_settings.max_mb,
        );
        let (limits, step) = (512..=16384, 512u32);

        // also get all javas into an iced_aw::Wrap
        let mut java_wrap = Wrap::with_elements(vec![]).spacing(4.0).line_spacing(4.0);

        if let Some(javas) = self.cached_javas.as_ref() {
            for (major, install) in javas.iter().rev() {
                let selected = inst
                    .settings
                    .java_install
                    .as_ref()
                    .is_some_and(|j| j.java_bin == install.java_bin);

                let btn: Tooltip<'static, Message> = tooltip(
                    button(text(t!("java_manager.java", major = major)))
                        .style(if selected {
                            button::primary
                        } else {
                            button::secondary
                        })
                        .on_press(Message::InstanceConf(InstanceConfMsg::Java(
                            JavaMsg::JavaChange(install.clone()),
                        ))),
                    container(text(t!(
                        "java_manager.java_tooltip",
                        version = &install.version,
                        vendor = &install.vendor
                    )))
                    .style(container::bordered_box),
                    tooltip::Position::FollowCursor,
                );
                java_wrap = java_wrap.push(btn);
            }
        }

        let content = scrollable(
            column![
                page_title(t!("instance_settings_menu.java")),
                sub_title_sized(t!("instance_settings_menu.ram_limits"), 18.0),
                column![
                    sub_title(t!("instance_settings_menu.min_ram", value = min)),
                    slider(limits.clone(), min, |v| Message::InstanceConf(
                        InstanceConfMsg::Java(JavaMsg::MemChange(v, JavaRam::Min))
                    ))
                    .step(step),
                ]
                .padding(8)
                .spacing(4),
                column![
                    sub_title(t!("instance_settings_menu.max_ram", value = max)),
                    slider(limits.clone(), max, |v| Message::InstanceConf(
                        InstanceConfMsg::Java(JavaMsg::MemChange(v, JavaRam::Max))
                    ))
                    .step(step),
                ]
                .padding(8)
                .spacing(4),
                sub_title_sized(t!("java_manager.title"), 18.0),
                java_wrap,
            ]
            .padding(10)
            .spacing(10),
        );

        content.into()
    }
}
