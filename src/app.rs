use std::sync::{Arc, RwLock};
use eframe::egui;
use crate::model::item::Item;
use crate::model::map::{Station, SolarSystem, Region};
use crate::analyzer::Analyzer; // 確保 analyzer 路徑正確

// ui layout
pub struct MainWindow {
    pub region: Option<Region>,
    pub system: Option<SolarSystem>,
    pub base: Option<Station>,
    pub capacity: f32,
    pub capacity_input: String,

    all_regions: Arc<RwLock<Vec<Region>>>,
    all_systems: Arc<RwLock<Vec<SolarSystem>>>,
    all_bases: Arc<RwLock<Vec<Station>>>,
    all_items: Arc<RwLock<Vec<Item>>>,

    analyzer: Analyzer,
}

impl MainWindow {
    pub fn new() -> Self {
        let l_all_regions = Arc::new(RwLock::new(Vec::new()));
        let l_all_systems = Arc::new(RwLock::new(Vec::new()));
        let l_all_bases = Arc::new(RwLock::new(Vec::new()));
        let l_all_items = Arc::new(RwLock::new(Vec::new()));

        let mut l_analyzer = Analyzer::new(
            Arc::clone(&l_all_regions),
            Arc::clone(&l_all_systems),
            Arc::clone(&l_all_bases),
            Arc::clone(&l_all_items),
        );

        let _ = l_analyzer.init(); // 執行初始化

        Self {
            region: None,
            system: None,
            base: None,
            capacity: 0.0,
            capacity_input: String::new(),
            analyzer: l_analyzer,
            all_regions: l_all_regions,
            all_systems: l_all_systems,
            all_bases: l_all_bases,
            all_items: l_all_items,
        }
    }

    fn draw_region_picker(&mut self, ui: &mut egui::Ui) {
        let display_label = self.region.as_ref()
            .map(|r| r.get_name().to_string())
            .unwrap_or_else(|| "select...".to_string());

        ui.label("Region: ");
        egui::ComboBox::from_id_source("id_region_combo")
            .selected_text(&display_label)
            .show_ui(ui, |ui| {
                if let Ok(regions) = self.all_regions.read() {
                    for r in regions.iter() {
                        let res = ui.selectable_value(&mut self.region, Some(r.clone()), r.get_name());
                        if res.clicked() {
                            self.system = None;
                            println!("Region Selected: {} - {}", r.get_id(), r.get_name());

                        }
                    }
                }
            });
    }

    fn draw_system_picker(&mut self, ui: &mut egui::Ui) {
        /*
        let display_label = self.region.as_ref()
            .map(|r| r.get_name().to_string())
            .unwrap_or_else(|| "select...".to_string());

        ui.label("System: ");
        egui::ComboBox::from_id_source("id_system_combo")
            .selected_text(&display_label)
            .show_ui(ui, |ui| {
                if let Ok(regions) = self.all_systems.read() {
                    for r in regions.iter() {
                        let name_label = r.get_name().unwrap_or_else(|| "Unknown".to_string());
                        let res = ui.selectable_value(
                            &mut self.system,
                            Some(r.clone()),
                            name_label
                        );
                        if res.clicked() {
                            self.system = None;
                            println!("Region Selected: {} - {}", r.get_id(), r.get_name());

                        }
                    }
                }
            });
         */
    }
}

impl eframe::App for MainWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label("Location");

                    egui::Grid::new("mGrid").num_columns(2).spacing([10.0, 10.0]).show(ui, |ui| {

                        self.draw_region_picker(ui);
                        ui.end_row();
                        self.draw_system_picker(ui);
                        ui.end_row();
                    });
                });
            });
        });
    }
}