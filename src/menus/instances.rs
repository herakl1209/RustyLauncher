use crate::downloads::BatchLabel;
use crate::instances::Loader;
use crate::moyang::VersionType;
use crate::utils::{themed_container, tr, trs, ui_utils};
use crate::{App, DownloadMessage, InstanceConfMsg, InstancePopupMessage, Message};
use iced::Alignment::Center;
use iced::Length::Shrink;
use iced::widget::text::Wrapping;
use iced::widget::{
    Column, Row, button, center, column, container, grid, mouse_area, progress_bar, radio,
    responsive, row, scrollable, text, text_input, tooltip,
};
use iced::{Element, Fill};
use iced_aw::Spinner;
use iced_dialog::dialog;
use iced_palace::widget::ellipsized_text;

impl App {
    pub(crate) fn view_instance_menu_sidebar(&self) -> Element<'_, Message> {
        // sidebar
        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    t!("instances_menu.add_instance"),
                    crate::icons::plus(),
                    Message::InstancePopup(InstancePopupMessage::Open)
                ),
                self.create_sidebar_button(
                    t!("instances_menu.open_folder"),
                    crate::icons::folder(),
                    Message::OpenInstancesFolder
                ),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }

    // Move over the instance grid to a separate function, I don't like the view being so cluttered
    pub(crate) fn view_instance_grid(&self) -> Element<'_, Message> {
        let mut instances = grid![]
            .spacing(8)
            .fluid(150)
            .height(grid::aspect_ratio(150, 100));
        let no_instances = center(ui_utils::page_title(t!("instances_menu.no_profiles")))
            .width(Fill)
            .height(Fill);

        let Some(scanned_instances) = &self.cached_instances else {
            // Return early with a loading menu...
            return center(
                column![
                    Spinner::new().width(100).height(100).circle_radius(10.0),
                    tr("instances_menu.waiting_profiles").size(32)
                ]
                .align_x(Center)
                .spacing(5),
            )
            .into();
        };

        if !scanned_instances.is_empty() {
            for instance in scanned_instances.iter() {
                let path = instance.path.clone();
                let is_hovered = self.hovered_instance.as_ref() == Some(&path);
                let display_name = instance.metadata.display_name.clone();

                let card = if is_hovered {
                    container(
                        column![
                            ellipsized_text(display_name).size(12).height(16),
                            row![
                                button(crate::icons::play())
                                    .on_press(Message::Dummy)
                                    .style(button::success),
                                button(crate::icons::settings()).on_press(Message::InstanceConf(
                                    InstanceConfMsg::Open(instance.clone())
                                )),
                                button(crate::icons::delete())
                                    .on_press(Message::Dummy)
                                    .style(button::danger)
                            ]
                            .spacing(2)
                        ]
                        .spacing(4)
                        .align_x(Center),
                    )
                    .padding(8)
                } else {
                    container(center(
                        ellipsized_text(display_name).wrapping(Wrapping::Glyph),
                    ))
                }
                .style(themed_container(is_hovered, 0.0)) // specific niche
                .width(150)
                .height(100);

                let wrapped = mouse_area(card)
                    .on_enter(Message::HoveredInstance(Some(path.clone())))
                    .on_exit(Message::HoveredInstance(None));

                instances = instances.push(wrapped);
            }
        };

        match scanned_instances.is_empty() {
            true => no_instances.into(),
            false => instances.into(),
        }
    }

    pub(crate) fn view_instance_base(&self) -> Element<'_, Message> {
        row![
            self.view_instance_menu_sidebar(),
            scrollable(container(self.view_instance_grid()).padding(10))
                .width(Fill)
                .height(Fill)
        ]
        .into()
    }

    pub(crate) fn view_instance_menu(&self) -> Element<'_, Message> {
        // let base = row![
        //     // sidebar
        //     self.view_instance_menu_sidebar(),
        //     // content
        //     scrollable(container(self.view_instance_grid()).padding(10))
        //         .width(Fill)
        //         .height(Fill)
        // ]
        // .height(Fill);

        // Return VERY early with downloads if its open
        if self.download_progress.is_some() {
            // let (element, label) = self.view_downloads_popup();
            // return dialog(true, base, element)
            //     .title(label)
            //     .on_press(Message::Dummy)
            //     .max_width(550)
            //     .max_height(550)
            //     .into();

            return responsive(|size| {
                let (element, label) = self.view_downloads_popup();
                dialog(true, self.view_instance_base(), element)
                    .title(label)
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.7)
                    .max_height(size.height * 0.7)
                    .into()
            })
            .into();
        }

        // Return early with instance popup if it's open
        if self.instance_popup.open {
            // return dialog(true, base, self.view_instance_creation())
            //     .title(t!("instance_creation_popup.profile_creation_title"))
            //     .on_press(Message::InstancePopup(InstancePopupMessage::Cancel))
            //     .max_width(550)
            //     .max_height(550)
            //     .into();

            return responsive(|size| {
                dialog(
                    true,
                    self.view_instance_base(),
                    self.view_instance_creation(),
                )
                .title(t!("instance_creation_popup.profile_creation_title"))
                .on_press(Message::InstancePopup(InstancePopupMessage::Cancel))
                .max_width(size.width * 0.6)
                .max_height(size.height * 1.0)
                .into()
            })
            .into();
        }

        // dialog(
        //     self.instance_settings_popup.open,
        //     base,
        //     self.view_instance_settings(),
        // )
        // .title(t!("instance_settings_menu.title"))
        // .on_press(Message::InstanceConf(InstanceConfMsg::Close))
        // .max_width(550)
        // .max_height(400)
        // .into()
        responsive(|size| {
            dialog(
                self.instance_settings_popup.open,
                self.view_instance_base(),
                self.view_instance_settings(),
            )
            .title(t!("instance_settings_menu.title"))
            .on_press(Message::InstanceConf(InstanceConfMsg::Close))
            .max_width(size.width * 0.6)
            .max_height(size.height * 0.8)
            .into()
        })
        .into()
    }

    pub(crate) fn view_instance_creation(&self) -> Element<'_, Message> {
        let mut version_column: Column<'_, Message> = column![].spacing(6);

        if let Some(vm) = &self.cached_vm {
            for version in vm
                .versions
                .iter()
                .filter(|v| v.version_type == self.instance_popup.ver_type)
            {
                let id = version.id.clone();
                let selected = id == self.instance_popup.meta.version;
                version_column = version_column.push(
                    button(text(id.clone()))
                        .width(Fill)
                        .on_press(Message::InstancePopup(InstancePopupMessage::VersionChange(
                            id,
                        )))
                        .style(if selected {
                            button::primary
                        } else {
                            button::secondary
                        }),
                )
            }
        } else {
            version_column =
                version_column.push(Spinner::new().width(32).height(32).circle_radius(5.0))
        }

        let refresh_button = button(tr("misc.refresh"))
            .on_press_maybe(
                self.cached_vm
                    .as_ref()
                    .map(|_| Message::InstancePopup(InstancePopupMessage::Refresh)),
            )
            .height(32)
            .width(Shrink);

        let selected = Some(self.instance_popup.meta.loader);
        let on_loader = |l| Message::InstancePopup(InstancePopupMessage::LoaderChange(l));

        let selected_ver_type = Some(self.instance_popup.ver_type);
        let on_ver_type = |v| Message::InstancePopup(InstancePopupMessage::VersionTypeChange(v));

        let version_row: Row<'_, Message> = row![
            tooltip(
                radio(
                    t!("instance_creation_popup.release"),
                    VersionType::Release,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.release_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio(
                    t!("instance_creation_popup.snapshot"),
                    VersionType::Snapshot,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.snapshot_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio(
                    t!("instance_creation_popup.beta"),
                    VersionType::OldBeta,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.beta_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio(
                    t!("instance_creation_popup.alpha"),
                    VersionType::OldAlpha,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.alpha_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            )
        ]
        .spacing(12);

        let loader_row = row![
            tooltip(
                radio("Vanilla", Loader::Vanilla, selected, on_loader),
                container(tr("instance_creation_popup.vanilla_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Fabric", Loader::Fabric, selected, on_loader),
                container(tr("instance_creation_popup.fabric_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Quilt", Loader::Quilt, selected, on_loader),
                container(tr("instance_creation_popup.quilt_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("NeoForge", Loader::NeoForge, selected, on_loader),
                container(tr("instance_creation_popup.neoforge_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Forge", Loader::Forge, selected, on_loader),
                container(tr("instance_creation_popup.forge_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
        ]
        .spacing(12);

        let placeholder = trs("instance_creation_popup.profile_name_input");
        let name = self.instance_popup.name.clone(); // required to.. fix borrowed data escaping
        let errors = self.instance_popup.errors.clone(); // also required

        column![
            ui_utils::sub_title(t!("instance_creation_popup.profile_name")),
            text_input(&placeholder, &name)
                .on_input(|s| Message::InstancePopup(InstancePopupMessage::NameChange(s))),
            version_row,
            scrollable(version_column).height(300),
            loader_row,
            // Sadly, in this row we have to use raw buttons, no way around it...
            row![
                button(tr("misc.create"))
                    .on_press(Message::InstancePopup(InstancePopupMessage::Create)),
                refresh_button,
                text(errors)
            ]
            .spacing(8),
        ]
        .spacing(8)
        .into()
    }

    pub(crate) fn view_downloads_popup(&self) -> (Element<'_, Message>, String) {
        let updater =
            column![Spinner::new().width(70).height(70).circle_radius(7.0)].align_x(Center);

        let Some(ref progress) = self.download_progress else {
            return (updater.into(), t!("misc.loading").to_string());
        };

        let Ok(p) = progress.lock() else {
            return (updater.into(), t!("misc.loading").to_string());
        };

        let label = match p.current_batch {
            BatchLabel::Libraries => trs("download_progress.libraries"),
            BatchLabel::Assets => trs("download_progress.assets"),
            BatchLabel::Injector => trs("download_progress.injector"),
            BatchLabel::Client => trs("download_progress.client"),
            BatchLabel::Mods => trs("minecraft_terms.mods"),
            BatchLabel::Resourcepacks => trs("minecraft_terms.resourcepacks"),
            BatchLabel::Shaderpacks => trs("minecraft_terms.shaderpacks"),
            _ => "(?)".to_string(),
        };

        (
            column![
                ui_utils::sub_title(&p.current_file),
                row![
                    progress_bar(
                        0.0..=100.0,
                        p.bytes_downloaded as f32 / p.bytes_total as f32
                    ),
                    text(format!("{} / {}", p.files_done, p.files_total))
                ]
                .spacing(4),
                iced_dialog::button(
                    t!("misc.cancel"),
                    Message::Download(DownloadMessage::Cancel)
                )
            ]
            .spacing(8)
            .into(),
            t!("download_progress.downloading", name = label).to_string(),
        )
    }
}
