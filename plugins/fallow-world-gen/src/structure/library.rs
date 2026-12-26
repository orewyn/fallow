//! The pools and templates that assembly reads, of the data packs and of one data directory.

use crate::fs::PathBuf;
use crate::sync::{Mutex, RefCell};
use alloc::borrow::ToOwned as _;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::convert::Infallible;

use orewyn::chunks::behaviour::DataPacks;

use super::data::read_json;
use super::geom::{BBox, Direction, Pos, Rotation};
use super::pool::{Element, ElementKind, Pool, parse_pool};
use super::template::{Jigsaw, Template};
use crate::data::{DataError, packed, vanilla_name};
use crate::random::{LegacyRandom, RandomSource};
use crate::shared::Shared;

/// What was read of the files of one data directory, never of a data pack.
#[derive(Default)]
struct Disk {
    pools: Mutex<BTreeMap<String, Option<Arc<Pool>>>>,
    templates: Mutex<BTreeMap<String, Arc<Template>>>,
}

/// Shared by the libraries of all workers, so that each file is read and parsed once.
static DISK: Shared<PathBuf, Disk> = Shared::new();

/// The pools and templates of one data directory, loaded on first use.
pub struct Library {
    pub(super) root: PathBuf,
    /// The data packs that win over `root`.
    packs: Option<Arc<dyn DataPacks>>,
    disk: Arc<Disk>,
    pools: RefCell<BTreeMap<String, Option<Arc<Pool>>>>,
    templates: RefCell<BTreeMap<String, Arc<Template>>>,
    max_sizes: RefCell<BTreeMap<String, i32>>,
    pub(super) tags: RefCell<BTreeMap<String, Arc<BTreeSet<String>>>>,
}

impl Library {
    /// A library over `data/vanilla/<version>/data/minecraft`.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        let disk = match DISK.get(&root, || Ok::<_, Infallible>(Disk::default())) {
            Ok(disk) => disk,
            Err(never) => match never {},
        };
        Self {
            root,
            disk,
            packs: None,
            pools: RefCell::default(),
            templates: RefCell::default(),
            max_sizes: RefCell::default(),
            tags: RefCell::default(),
        }
    }

    /// The same library, with the pools and templates of `packs` in front.
    #[must_use]
    pub fn with_packs(mut self, packs: Arc<dyn DataPacks>) -> Self {
        self.packs = Some(packs);
        self
    }

    fn disk_pool(&self, id: &str) -> Result<Option<Arc<Pool>>, DataError> {
        if let Some(p) = self.disk.pools.lock().get(id) {
            return Ok(p.clone());
        }
        let file = vanilla_name(id).map(|name| {
            self.root
                .join(format!("worldgen/template_pool/{name}.json"))
        });
        let pool = match file {
            Some(file) if file.exists() => Some(Arc::new(parse_pool(&read_json(&file)?, id)?)),
            _ => None,
        };
        let mut pools = self.disk.pools.lock();
        Ok(pools.entry(id.to_owned()).or_insert(pool).clone())
    }

    fn disk_template(&self, id: &str) -> Result<Arc<Template>, DataError> {
        if let Some(t) = self.disk.templates.lock().get(id) {
            return Ok(Arc::clone(t));
        }
        let t = Arc::new(Template::load(&self.root, id)?);
        let mut templates = self.disk.templates.lock();
        Ok(Arc::clone(templates.entry(id.to_owned()).or_insert(t)))
    }

    /// The pool `id`, or `None` when neither the data packs nor the data have one.
    ///
    /// # Errors
    /// When the file is malformed.
    pub fn pool(&self, id: &str) -> Result<Option<Arc<Pool>>, DataError> {
        if let Some(p) = self.pools.borrow().get(id) {
            return Ok(p.clone());
        }
        let pool = match packed(self.packs.as_ref(), "worldgen/template_pool", id) {
            Some(json) => Some(Arc::new(parse_pool(&json?, id)?)),
            None => self.disk_pool(id)?,
        };
        self.pools.borrow_mut().insert(id.to_owned(), pool.clone());
        Ok(pool)
    }

    /// The template `id`.
    ///
    /// # Errors
    /// When the file is missing or malformed.
    pub fn template(&self, id: &str) -> Result<Arc<Template>, DataError> {
        if let Some(t) = self.templates.borrow().get(id) {
            return Ok(Arc::clone(t));
        }
        let t = match packed(self.packs.as_ref(), "structure", id) {
            Some(json) => Arc::new(Template::parse(&json?, id)?),
            None => self.disk_template(id)?,
        };
        self.templates
            .borrow_mut()
            .insert(id.to_owned(), Arc::clone(&t));
        Ok(t)
    }

    /// `getBoundingBox` of a non-empty element placed at `pos`.
    ///
    /// # Errors
    /// When a template cannot be read.
    pub fn bounding_box(
        &self,
        element: &Element,
        pos: Pos,
        rotation: Rotation,
    ) -> Result<BBox, DataError> {
        Ok(match &element.kind {
            ElementKind::Single { template, .. } => {
                rotation.template_box(pos, self.template(template)?.size)
            }
            ElementKind::List(parts) => {
                let mut all: Option<BBox> = None;
                for part in parts
                    .iter()
                    .filter(|p| !matches!(p.kind, ElementKind::Empty))
                {
                    let b = self.bounding_box(part, pos, rotation)?;
                    all = Some(all.map_or(b, |a| a.union(b)));
                }
                all.ok_or_else(|| DataError::invalid("empty list element"))?
            }
            ElementKind::Feature(_) | ElementKind::Empty => BBox { min: pos, max: pos },
        })
    }

    /// `getShuffledJigsawBlocks`: the jigsaws of an element at `pos`, shuffled, then ordered
    /// by selection priority.
    ///
    /// # Errors
    /// When a template cannot be read.
    pub fn jigsaws(
        &self,
        element: &Element,
        pos: Pos,
        rotation: Rotation,
        random: &mut LegacyRandom,
    ) -> Result<Vec<Jigsaw>, DataError> {
        Ok(match &element.kind {
            ElementKind::Single { template, .. } => {
                let template = self.template(template)?;
                let mut out: Vec<Jigsaw> = template
                    .jigsaws
                    .iter()
                    .map(|j| Jigsaw {
                        pos: super::geom::add(rotation.apply(j.pos), pos),
                        front: rotation.turn(j.front),
                        top: rotation.turn(j.top),
                        ..j.clone()
                    })
                    .collect();
                random.shuffle(&mut out);
                out.sort_by_key(|j| core::cmp::Reverse(j.selection_priority));
                out
            }
            ElementKind::List(parts) => match parts.first() {
                Some(first) => self.jigsaws(first, pos, rotation, random)?,
                None => Vec::new(),
            },
            ElementKind::Feature(_) => {
                let empty: Arc<str> = Arc::from("minecraft:empty");
                vec![Jigsaw {
                    pos,
                    front: Direction::Down,
                    top: Direction::South,
                    rollable: true,
                    name: None,
                    pool: Arc::clone(&empty),
                    target: empty,
                    placement_priority: 0,
                    selection_priority: 0,
                }]
            }
            ElementKind::Empty => Vec::new(),
        })
    }

    /// `getMaxSize`: the tallest element of a pool.
    ///
    /// # Errors
    /// When a pool or a template cannot be read.
    pub fn max_height(&self, id: &str) -> Result<i32, DataError> {
        if let Some(&h) = self.max_sizes.borrow().get(id) {
            return Ok(h);
        }
        let mut height = 0;
        if let Some(pool) = self.pool(id)? {
            for e in &pool.elements {
                if !matches!(e.kind, ElementKind::Empty) {
                    let b = self.bounding_box(e, [0; 3], Rotation::None)?;
                    height = height.max(b.y_span());
                }
            }
        }
        self.max_sizes.borrow_mut().insert(id.to_owned(), height);
        Ok(height)
    }
}
