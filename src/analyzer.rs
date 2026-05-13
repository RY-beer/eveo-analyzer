
pub const STATIC_STR : &str = "eve-online-static-data";
pub const REGION_STR : &str = "mapRegions";
pub const SYSTEM_STR : &str = "mapSolarSystems";
pub const STATION_STR : &str = "npcStations";
pub const GATE_STR : &str = "mapStargates";
pub const ITEM_STR : &str = "types";

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, RwLock};
use std::path::PathBuf;
use serde_json;
use serde::de::DeserializeOwned;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::model::map::Region;
use crate::model::map::SolarSystem;
use crate::model::map::Station;
use crate::model::item::Item;

// main function entrance
pub struct Analyzer {
    all_regions: Arc<RwLock<Vec<Region>>>,
    all_systems: Arc<RwLock<Vec<SolarSystem>>>,
    all_bases: Arc<RwLock<Vec<Station>>>,
    all_items: Arc<RwLock<Vec<Item>>>,

    selected_region: Option<Region>,
    selected_system: Option<SolarSystem>,
    is_scanning: bool,
}

impl Analyzer {
    pub fn new(regions: Arc<RwLock<Vec<Region>>>, systems: Arc<RwLock<Vec<SolarSystem>>>,
               bases: Arc<RwLock<Vec<Station>>>, items: Arc<RwLock<Vec<Item>>>) -> Self {
        Self {
            all_regions: regions,
            all_systems: systems,
            all_bases: bases,
            all_items: items,

            selected_region: None,
            selected_system: None,
            is_scanning: false,
        }
    }

    pub fn run_scan(&mut self, id_system: i32, space: f32) {

    }

    pub fn init(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let path_region: PathBuf = [STATIC_STR, &format!("{}.jsonl", REGION_STR)].iter().collect();
        let path_system: PathBuf = [STATIC_STR, &format!("{}.jsonl", SYSTEM_STR)].iter().collect();
        let path_station: PathBuf = [STATIC_STR, &format!("{}.jsonl", STATION_STR)].iter().collect();
        let path_gate: PathBuf = [STATIC_STR, &format!("{}.jsonl", GATE_STR)].iter().collect();
        let path_item: PathBuf = [STATIC_STR, &format!("{}.jsonl", ITEM_STR)].iter().collect();

        *self.all_regions.write().map_err(|_| "Lock poisoned")? = load_jsonl(path_region)?;
        println!("regions loaded");

        let systems_l: Vec<SolarSystem> = load_jsonl(path_system)?;
        let system_map: HashMap<i32,  SolarSystem> = systems_l
            .iter()
            .map(|s| (s.get_id(), SolarSystem::new(Some(s.get_id()),
                                                   Some(s.get_name().to_string()),
                                                   None,
                                                   Some(s.get_region_id()))))
            .collect();
        *self.all_systems.write().unwrap() = systems_l;
        println!("systems loaded");

        let mut raw_stations: Vec<Station> = load_jsonl(path_station)?;

        raw_stations.iter_mut().for_each(|s| {
            let sys_name = system_map.get(&s.system_id())
                .map(|n| n.get_name())
                .unwrap_or("Unknown");
            let full_name = format!("{} {}", sys_name, s.index());
            //println!("station loaded: {}", full_name);
            s.set_name(&full_name);
        });

        let mut lock = self.all_bases.write().expect("Failed to acquire write lock");
        *lock = raw_stations;
        println!("stations loaded");

        *self.all_items.write().map_err(|_| "Lock poisoned")? = load_jsonl(path_item)?;
        println!("items loaded");

        Ok(())
    }
}

type SolarSystemMap = HashMap<i32, Vec<i32>>;

fn get_jumps(map: &SolarSystemMap, start: i32, end: i32) -> i32 {
    if start == end { return 0; }

    let mut queue = VecDeque::new();
    let mut visited = HashMap::new(); // 記錄走過的星系與距離

    queue.push_back(start);
    visited.insert(start, 0);

    while let Some(current) = queue.pop_front() {
        let dist = visited[&current];

        if let Some(neighbors) = map.get(&current) {
            for &neighbor in neighbors {
                if !visited.contains_key(&neighbor) {
                    if neighbor == end {
                        return dist + 1;
                    }
                    visited.insert(neighbor, dist + 1);
                    queue.push_back(neighbor);
                }
            }
        }
    }
    -1
}

pub fn load_jsonl<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<Vec<T>, Box<dyn std::error::Error>> {
    let path_ref = path.as_ref();
    println!("loading: {:?}", path_ref);
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let data = reader
        .lines()
        .filter_map(|line| {
            let line_text = line.ok()?;
            serde_json::from_str::<T>(&line_text).ok()
        })
        .collect();

    Ok(data)
}