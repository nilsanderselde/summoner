use super::*;

impl StemsExportView {
    /// egui UI rendering implementation.
    #[cfg(feature = "gui")]
    pub fn show(&mut self, ui: &mut Ui) {
        let dark = ui.visuals().dark_mode;
        let muted = if dark {
            Color32::from_rgb(148, 163, 184)
        } else {
            Color32::from_rgb(71, 85, 105)
        };
        let btn_inactive_bg = if dark {
            Color32::from_rgb(30, 41, 59)
        } else {
            Color32::from_rgb(226, 232, 240)
        };
        let tab_inactive_bg = if dark {
            Color32::from_rgb(15, 23, 42)
        } else {
            Color32::from_rgb(241, 245, 249)
        };
        let tab_border = if dark {
            Color32::from_rgb(51, 65, 85)
        } else {
            Color32::from_rgb(203, 213, 225)
        };
        ui.vertical(|ui| {
            // Header Preset Strip
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Preset:").strong().color(muted));
                let presets = [
                    StemPresetQuickPick::StudioMasterWav,
                    StemPresetQuickPick::CdQualityWav,
                    StemPresetQuickPick::StreamingReadyNormalized,
                    StemPresetQuickPick::BroadcastEbuR128,
                    StemPresetQuickPick::HiResFlacArchive,
                    StemPresetQuickPick::GameAudioCleanLoops,
                ];
                for p in presets {
                    let is_active = self.preset == p;
                    let text = RichText::new(p.short_name())
                        .font(FontId::proportional(12.0))
                        .color(if is_active {
                            Color32::from_rgb(255, 255, 255)
                        } else {
                            muted
                        });
                    let btn = egui::Button::new(text).fill(if is_active {
                        Color32::from_rgb(14, 165, 233)
                    } else {
                        btn_inactive_bg
                    });
                    if ui.add_sized(Vec2::new(95.0, 32.0), btn).clicked() {
                        self.apply_preset(p);
                    }
                }
            });

            ui.add_space(8.0);

            // Tab Navigation Bar
            ui.horizontal(|ui| {
                let tabs = [
                    (StemsExportTab::FormatQuality, "Format & Quality"),
                    (StemsExportTab::TracksSelection, "Stem Tracks"),
                    (StemsExportTab::LoudnessCompliance, "Loudness Compliance"),
                    (StemsExportTab::NamingOutput, "Naming & Output"),
                ];
                for (tab, label) in tabs {
                    let is_active = self.active_tab == tab;
                    let text = RichText::new(label)
                        .font(FontId::proportional(13.0))
                        .strong()
                        .color(if is_active {
                            if dark {
                                Color32::from_rgb(255, 255, 255)
                            } else {
                                Color32::from_rgb(15, 23, 42)
                            }
                        } else {
                            muted
                        });
                    let btn = egui::Button::new(text)
                        .fill(if is_active {
                            Color32::from_rgb(56, 189, 248)
                        } else {
                            tab_inactive_bg
                        })
                        .stroke(Stroke::new(1.0_f32, tab_border));
                    if ui.add_sized(Vec2::new(150.0, 36.0), btn).clicked() {
                        self.active_tab = tab;
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();

            // Tab Content Panes
            match self.active_tab {
                StemsExportTab::FormatQuality => self.show_tab_format_quality(ui),
                StemsExportTab::TracksSelection => self.show_tab_tracks_selection(ui),
                StemsExportTab::LoudnessCompliance => self.show_tab_loudness_compliance(ui),
                StemsExportTab::NamingOutput => self.show_tab_naming_output(ui),
            }

            ui.add_space(12.0);
            ui.separator();

            // Bottom Action & Progress Bar
            self.show_bottom_action_bar(ui);
        });
    }

    #[cfg(feature = "gui")]
    fn show_tab_format_quality(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Column 1: Format & Bit Depth
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Target Audio Format")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(Color32::from_rgb(226, 232, 240)),
                );
                ui.add_space(4.0);

                let formats = [
                    (StemExportFormat::Wav, "WAV (Linear PCM Audio)"),
                    (StemExportFormat::Aiff, "AIFF (Apple PCM Audio)"),
                    (StemExportFormat::Flac, "FLAC (Lossless Free Audio)"),
                    (StemExportFormat::Ogg, "OGG (Vorbis Compressed)"),
                    (StemExportFormat::Mp3, "MP3 (320 kbps CBR + ID3v2)"),
                ];
                for (fmt, lbl) in formats {
                    if ui.radio_value(&mut self.format, fmt, lbl).clicked() {
                        self.preset = StemPresetQuickPick::StudioMasterWav;
                    }
                }

                ui.add_space(10.0);
                ui.label(
                    RichText::new("Bit Depth")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(Color32::from_rgb(226, 232, 240)),
                );
                ui.add_space(4.0);
                ui.radio_value(
                    &mut self.bit_depth,
                    BitDepth::Bit16,
                    "16-bit PCM (CD Standard)",
                );
                ui.radio_value(
                    &mut self.bit_depth,
                    BitDepth::Bit24,
                    "24-bit PCM (Studio Standard)",
                );
                ui.radio_value(
                    &mut self.bit_depth,
                    BitDepth::Bit32Float,
                    "32-bit Float (High Dynamic Range)",
                );
            });

            ui.add_space(24.0);

            // Column 2: Sample Rate & Tail Decay
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Sample Rate")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(Color32::from_rgb(226, 232, 240)),
                );
                ui.add_space(4.0);

                let rates = [44100, 48000, 88200, 96000, 192000];
                ui.horizontal_wrapped(|ui| {
                    for r in rates {
                        let is_active = self.sample_rate == r;
                        let text = RichText::new(format!("{} kHz", r as f32 / 1000.0))
                            .font(FontId::proportional(12.0))
                            .color(if is_active {
                                Color32::from_rgb(255, 255, 255)
                            } else if ui.visuals().dark_mode {
                                Color32::from_rgb(148, 163, 184)
                            } else {
                                Color32::from_rgb(51, 65, 85)
                            });
                        let btn = egui::Button::new(text).fill(if is_active {
                            Color32::from_rgb(16, 185, 129)
                        } else if ui.visuals().dark_mode {
                            Color32::from_rgb(30, 41, 59)
                        } else {
                            Color32::from_rgb(226, 232, 240)
                        });
                        if ui.add_sized(Vec2::new(75.0, 32.0), btn).clicked() {
                            self.sample_rate = r;
                        }
                    }
                });

                ui.add_space(10.0);
                ui.label(
                    RichText::new("Tail Decay & Trimming")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(Color32::from_rgb(226, 232, 240)),
                );
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label("Reverb / Delay Tail:");
                    ui.add(
                        egui::Slider::new(&mut self.tail_decay_seconds, 0.0..=10.0).suffix(" s"),
                    );
                });

                ui.checkbox(&mut self.trim_silence, "Trim Trailing Silence");
                if self.trim_silence {
                    ui.horizontal(|ui| {
                        ui.label("Silence Threshold:");
                        ui.add(
                            egui::Slider::new(&mut self.silence_threshold_db, -80.0..=-40.0)
                                .suffix(" dB"),
                        );
                    });
                }

                ui.checkbox(
                    &mut self.dither_enabled,
                    "TPDF Triangular Dithering (for 16-bit)",
                );
            });
        });
    }

    #[cfg(feature = "gui")]
    fn show_tab_tracks_selection(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui
                .add_sized(Vec2::new(100.0, 32.0), egui::Button::new("☑ Select All"))
                .clicked()
            {
                self.select_all();
            }
            if ui
                .add_sized(Vec2::new(100.0, 32.0), egui::Button::new("☐ Deselect All"))
                .clicked()
            {
                self.deselect_all();
            }
            if ui
                .add_sized(Vec2::new(100.0, 32.0), egui::Button::new("Invert"))
                .clicked()
            {
                self.invert_selection();
            }

            ui.separator();
            ui.checkbox(&mut self.include_master, "Include Master Mix Bus Stem");
            ui.checkbox(&mut self.group_by_bus, "Group into Bus Subfolders");
        });

        ui.add_space(8.0);

        egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| {
                egui::Grid::new("stems_tracks_grid")
                    .striped(true)
                    .min_col_width(80.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Export")
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.label(
                            RichText::new("Track Name")
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.label(
                            RichText::new("Bus Target")
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.label(
                            RichText::new("Peak")
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.label(
                            RichText::new("LUFS")
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.label(
                            RichText::new("True Peak")
                                .strong()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                        ui.end_row();

                        for track in &mut self.tracks {
                            ui.checkbox(&mut track.is_selected, "");
                            ui.label(
                                RichText::new(&track.track_name)
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                            ui.label(track.bus_target.as_deref().unwrap_or("Master"));
                            ui.label(format!("{:.1} dBFS", track.peak_db));
                            ui.label(format!("{:.1} LUFS", track.integrated_lufs));

                            let tp_color = if track.true_peak_dbtp > -1.0 {
                                Color32::from_rgb(245, 158, 11) // Warning amber
                            } else {
                                Color32::from_rgb(16, 185, 129) // Green
                            };
                            ui.label(
                                RichText::new(format!("{:.1} dBTP", track.true_peak_dbtp))
                                    .color(tp_color),
                            );
                            ui.end_row();
                        }

                        if self.include_master {
                            ui.label(RichText::new("★").color(Color32::from_rgb(245, 158, 11)));
                            ui.label(
                                RichText::new("Master_Mix (Stereo Master Bus)")
                                    .strong()
                                    .color(Color32::from_rgb(56, 189, 248)),
                            );
                            ui.label("Main Out");
                            ui.label("-0.2 dBFS");
                            ui.label("-14.0 LUFS");
                            ui.label(
                                RichText::new("-0.2 dBTP").color(Color32::from_rgb(245, 158, 11)),
                            );
                            ui.end_row();
                        }
                    });
            });
    }

    #[cfg(feature = "gui")]
    fn show_tab_loudness_compliance(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Compliance Standard")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(Color32::from_rgb(226, 232, 240)),
                );
                ui.add_space(4.0);

                let standards = [
                    LoudnessStandard::SpotifyYouTube,
                    LoudnessStandard::AppleMusic,
                    LoudnessStandard::EbuR128,
                    LoudnessStandard::AtscA85,
                    LoudnessStandard::AesTd1004,
                    LoudnessStandard::ClubDj,
                    LoudnessStandard::RawPeak,
                    LoudnessStandard::Bypass,
                ];

                for std in standards {
                    if ui.radio_value(&mut self.loudness_standard, std, std.name()).clicked() {
                        self.normalize_enabled = std != LoudnessStandard::Bypass;
                    }
                }
            });

            ui.add_space(20.0);

            // Telemetry & Warning Card
            ui.vertical(|ui| {
                let dark = ui.visuals().dark_mode;
                let heading_col = if dark {
                    Color32::from_rgb(226, 232, 240)
                } else {
                    Color32::from_rgb(15, 23, 42)
                };
                let card_bg = if dark {
                    Color32::from_rgb(15, 23, 42)
                } else {
                    Color32::from_rgb(241, 245, 249)
                };
                let card_border = if dark {
                    Color32::from_rgb(51, 65, 85)
                } else {
                    Color32::from_rgb(203, 213, 225)
                };
                let muted_col = if dark {
                    Color32::from_rgb(148, 163, 184)
                } else {
                    Color32::from_rgb(71, 85, 105)
                };
                let accent_blue =
                    crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248));
                ui.label(
                    RichText::new("Loudness & True Peak Telemetry")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(heading_col),
                );
                ui.add_space(4.0);

                egui::Frame::none()
                    .fill(card_bg)
                    .stroke(Stroke::new(1.0_f32, card_border))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Target Loudness:");
                            ui.label(
                                RichText::new(format!("{:.1} LUFS", self.loudness_standard.target_lufs()))
                                    .strong()
                                    .color(accent_blue),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label("Max True Peak Ceiling:");
                            ui.label(
                                RichText::new(format!("{:.1} dBTP", self.loudness_standard.max_true_peak_dbtp()))
                                    .strong()
                                    .color(muted_col),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label("Highest Stem Peak:");
                            ui.label(
                                RichText::new(format!("{:.1} dBTP", self.highest_true_peak_dbtp()))
                                    .strong()
                                    .color(heading_col),
                            );
                        });

                        let margin = self.true_peak_margin_dbtp();
                        ui.horizontal(|ui| {
                            ui.label("True Peak Margin:");
                            let margin_color = if margin >= 0.0 {
                                crate::theme::readable_accent(ui, Color32::from_rgb(16, 185, 129))
                            } else {
                                crate::theme::readable_accent(ui, Color32::from_rgb(239, 68, 68))
                            };
                            ui.label(
                                RichText::new(format!("{:+.1} dBTP", margin))
                                    .strong()
                                    .color(margin_color),
                            );
                        });

                        ui.add_space(8.0);
                        if let Some(msg) = self.warning_message() {
                            egui::Frame::none()
                                .fill(if dark {
                                    Color32::from_rgb(69, 26, 3)
                                } else {
                                    Color32::from_rgb(254, 243, 199)
                                })
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(245, 158, 11)))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(egui::Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(msg)
                                            .font(FontId::proportional(11.0))
                                            .color(if dark {
                                                Color32::from_rgb(253, 186, 116)
                                            } else {
                                                Color32::from_rgb(146, 64, 14)
                                            }),
                                    );
                                });
                        } else {
                            egui::Frame::none()
                                .fill(if dark {
                                    Color32::from_rgb(6, 78, 59)
                                } else {
                                    Color32::from_rgb(209, 250, 229)
                                })
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(16, 185, 129)))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(egui::Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Broadcast Compliant: All stems and master pass true-peak ceiling checks.")
                                            .font(FontId::proportional(11.0))
                                            .color(if dark {
                                                Color32::from_rgb(167, 243, 208)
                                            } else {
                                                Color32::from_rgb(6, 95, 70)
                                            }),
                                    );
                                });
                        }
                    });
            });
        });
    }

    #[cfg(feature = "gui")]
    fn show_tab_naming_output(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Destination Output Directory")
                    .font(FontId::proportional(14.0))
                    .strong()
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(380.0, 32.0),
                    egui::TextEdit::singleline(&mut self.output_dir),
                );
                #[cfg(feature = "gui")]
                if ui
                    .add_sized(Vec2::new(90.0, 32.0), egui::Button::new("Browse..."))
                    .clicked()
                {
                    #[cfg(feature = "rfd")]
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.output_dir = path.to_string_lossy().to_string();
                    }
                }
            });

            ui.add_space(10.0);
            ui.label(
                RichText::new("Naming Pattern Template Tokens")
                    .font(FontId::proportional(14.0))
                    .strong()
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                let tokens = [
                    ("{project}", "Project Name"),
                    ("{index}", "Track Index (01)"),
                    ("{name}", "Track Name"),
                    ("{bus}", "Bus Group"),
                    ("{sr}", "Sample Rate"),
                    ("{bit_depth}", "Bit Depth"),
                ];
                for (token, hint) in tokens {
                    if ui
                        .add_sized(Vec2::new(90.0, 28.0), egui::Button::new(token))
                        .on_hover_text(hint)
                        .clicked()
                    {
                        self.naming_pattern.push_str(token);
                    }
                }
            });

            ui.add_space(6.0);
            ui.add_sized(
                Vec2::new(480.0, 32.0),
                egui::TextEdit::singleline(&mut self.naming_pattern),
            );

            ui.add_space(10.0);
            let dark = ui.visuals().dark_mode;
            let heading_col = if dark {
                Color32::from_rgb(226, 232, 240)
            } else {
                Color32::from_rgb(15, 23, 42)
            };
            let muted_col = if dark {
                Color32::from_rgb(148, 163, 184)
            } else {
                Color32::from_rgb(71, 85, 105)
            };
            let card_bg = if dark {
                Color32::from_rgb(15, 23, 42)
            } else {
                Color32::from_rgb(241, 245, 249)
            };
            let card_border = if dark {
                Color32::from_rgb(51, 65, 85)
            } else {
                Color32::from_rgb(203, 213, 225)
            };
            let accent_blue = crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248));

            ui.label(
                RichText::new("Live Filename Preview")
                    .font(FontId::proportional(14.0))
                    .strong()
                    .color(heading_col),
            );
            ui.add_space(4.0);

            let preview_track =
                self.format_filename_preview(&self.project_name, 0, 1, "Drums", Some("Drums"));
            let preview_master = self.master_filename_preview(&self.project_name);

            egui::Frame::none()
                .fill(card_bg)
                .stroke(Stroke::new(1.0_f32, card_border))
                .rounding(Rounding::same(4.0))
                .inner_margin(egui::Margin::same(8.0))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("Track 1:  {}", preview_track))
                            .monospace()
                            .color(muted_col),
                    );
                    if self.include_master {
                        ui.label(
                            RichText::new(format!("Master:   {}", preview_master))
                                .monospace()
                                .color(accent_blue),
                        );
                    }
                });
        });
    }

    #[cfg(feature = "gui")]
    fn show_bottom_action_bar(&mut self, ui: &mut Ui) {
        let dark = ui.visuals().dark_mode;
        let muted_col = if dark {
            Color32::from_rgb(148, 163, 184)
        } else {
            Color32::from_rgb(71, 85, 105)
        };
        let accent_blue = crate::theme::readable_accent(ui, Color32::from_rgb(56, 189, 248));
        ui.horizontal(|ui| {
            let stems_count = self.total_stems_count();
            let est_size = self.estimated_size_mb(self.project_duration_seconds);

            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Queue: {} Stems • Estimated Total: {:.1} MB",
                        stems_count, est_size
                    ))
                    .font(FontId::proportional(13.0))
                    .color(muted_col),
                );
                if let Some(ref msg) = self.status_message {
                    ui.label(
                        RichText::new(msg)
                            .font(FontId::proportional(11.0))
                            .color(accent_blue),
                    );
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn_text = if self.is_exporting {
                    RichText::new("Rendering Stems...")
                        .font(FontId::proportional(14.0))
                        .strong()
                } else {
                    RichText::new("Start Stems Export")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(Color32::from_rgb(255, 255, 255))
                };

                let export_btn = egui::Button::new(btn_text)
                    .fill(Color32::from_rgb(14, 165, 233))
                    .min_size(Vec2::new(170.0, STEM_EXPORT_MIN_HIT_HEIGHT));

                if ui
                    .add_enabled(!self.is_exporting && stems_count > 0, export_btn)
                    .clicked()
                {
                    let dummy_proj = ProjectConfig::default();
                    let out_path = PathBuf::from(&self.output_dir);
                    let _ = self.execute_export(&dummy_proj, &out_path, None);
                }
            });
        });

        if self.is_exporting {
            ui.add_space(4.0);
            ui.add(egui::ProgressBar::new(self.export_progress).show_percentage());
        }
    }
}
