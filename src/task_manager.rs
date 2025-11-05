use chrono::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap; // We'll use this for faster loading
use std::fs::File;
use std::io::{BufReader, BufWriter, ErrorKind};
use std::rc::Rc;

//------------------------------------------------------------------
// 1. DATA-ONLY STRUCTS (For Serialization)
//------------------------------------------------------------------
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub is_completed: bool,
    created_at: DateTime<Local>,
}

// A new struct to represent a Project *on disk*.
// It only stores the task IDs, not the pointers.
#[derive(Debug, Serialize, Deserialize)]
struct SerializableProject {
    name: String,
    task_ids: Vec<u32>,
}

// A new struct to represent the *entire database* on disk.
#[derive(Debug, Serialize, Deserialize, Default)]
struct SerializableData {
    tasks: Vec<Task>,
    projects: Vec<SerializableProject>,
}

//------------------------------------------------------------------
// 2. "LIVE" APP STRUCTS (Using Smart Pointers)
//------------------------------------------------------------------
// Type alias for smart pointer
type SharedTask = Rc<RefCell<Task>>;

#[derive(Debug)]
pub struct Project {
    name: String,
    tasks: Vec<SharedTask>,
}

// TaskManager itself can no longer be Serialized/Deserialized
// because Rc/RefCell don't support it directly.
#[derive(Debug, Default)]
pub struct TaskManager {
    all_tasks: Vec<SharedTask>,
    projects: Vec<Project>,
}

//------------------------------------------------------------------
// 3. IMPLEMENTATIONS
//------------------------------------------------------------------
impl Task {
    pub fn new(id: u32, title: String) -> Self {
        Task {
            id,
            title,
            is_completed: false,
            created_at: Local::now(),
        }
    }
}

impl Project {
    pub fn new(name: String) -> Self {
        Project {
            name,
            tasks: Vec::new(),
        }
    }

    // Adds a cloned pointer to its list
    pub fn add_task(&mut self, task: SharedTask) {
        if !self.tasks.iter().any(|t| Rc::ptr_eq(t, &task)) {
            self.tasks.push(task);
        }
    }

    // Removes a task by its ID
    pub fn remove_task(&mut self, id: u32) {
        self.tasks.retain(|t| t.borrow().id != id);
    }

    // Lists the tasks *this project* knows about
    pub fn list_tasks(&self) {
        println!("--- Tasks in Project: {} ---", self.name);
        if self.tasks.is_empty() {
            println!("No tasks found.");
            return;
        }
        for task_rc in &self.tasks {
            let task = task_rc.borrow();
            let status = if task.is_completed { "[X]" } else { "[ ]" };
            println!("{} {} - {}", status, task.id, task.title);
        }
    }
}

impl TaskManager {
    pub fn new() -> Self {
        Self::default()
    }

    // --- Task Methods ---
    pub fn add_task(&mut self, title: String) {
        let next_id = self
            .all_tasks
            .iter()
            .map(|t| t.borrow().id)
            .max()
            .unwrap_or(0) + 1;

        let new_task = Task::new(next_id, title.clone());
        self.all_tasks
            .push(Rc::new(RefCell::new(new_task)));
        println!("Added task {}: {}", next_id, title);
    }

    pub fn remove_task(&mut self, id: u32) {
        let old_len = self.all_tasks.len();
        self.all_tasks.retain(|t| t.borrow().id != id);

        if self.all_tasks.len() < old_len {
            // Also remove from all projects
            for project in self.projects.iter_mut() {
                project.remove_task(id);
            }
            println!("Removed task {}.", id);
        } else {
            println!("Error: Task with ID {} not found.", id);
        }
    }

    pub fn list_tasks(&self) {
        if self.all_tasks.is_empty() {
            println!("No tasks to show.");
            return;
        }
        for task_rc in &self.all_tasks {
            let task = task_rc.borrow();
            let status = if task.is_completed { "[X]" } else { "[ ]" };
            println!("{} {} - {}", status, task.id, task.title);
        }
    }

    pub fn mark_task_as_completed(&mut self, id: u32) {
        if let Some(task_rc) = self.get_task_by_id(id) {
            task_rc.borrow_mut().is_completed = true;
            println!("Completed task {}: {}", id, task_rc.borrow().title);
        } else {
            println!("Error: Task with ID {} not found.", id);
        }
    }

    pub fn get_task_by_id(&self, id: u32) -> Option<SharedTask> {
        self.all_tasks
            .iter()
            .find(|t| t.borrow().id == id)
            .map(Rc::clone)
    }

    // --- Project Methods ---
    pub fn create_project(&mut self, name: String) {
        if self.projects.iter().any(|p| p.name == name) {
            println!("Error: Project with name '{}' already exists.", name);
        } else {
            println!("Created project '{}'.", name);
            self.projects.push(Project::new(name));
        }
    }

    pub fn list_projects(&self) {
        if self.projects.is_empty() {
            println!("No projects found.");
            return;
        }
        println!("--- Projects ---");
        for project in &self.projects {
            println!("- {} ({} tasks)", project.name, project.tasks.len());
        }
    }

    pub fn list_project_tasks(&self, name: &str) {
        if let Some(project) = self.projects.iter().find(|p| p.name == name) {
            project.list_tasks();
        } else {
            println!("Error: Project '{}' not found.", name);
        }
    }

    pub fn assign_task_to_project(&mut self, task_id: u32, project_name: &str) {
        // Find the task and project
        let task_to_add = match self.get_task_by_id(task_id) {
            Some(task) => task,
            None => {
                println!("Error: Task ID {} not found.", task_id);
                return;
            }
        };

        if let Some(project) = self.projects.iter_mut().find(|p| p.name == project_name) {
            project.add_task(task_to_add);
            println!("Assigned task {} to project '{}'.", task_id, project_name);
        } else {
            println!("Error: Project '{}' not found.", project_name);
        }
    }

    // --- Save/Load Methods ---
    pub fn save_to_file(&self, file_path: &str) {
        let mut serializable_data = SerializableData::default();

        // 1. Save tasks by cloning them
        serializable_data.tasks = self
            .all_tasks
            .iter()
            .map(|rc| rc.borrow().clone())
            .collect();

        // 2. Save projects by converting them to SerializableProject
        serializable_data.projects = self
            .projects
            .iter()
            .map(|project| SerializableProject {
                name: project.name.clone(),
                task_ids: project.tasks.iter().map(|rc| rc.borrow().id).collect(),
            })
            .collect();

        // 3. Write to file
        let file = File::create(file_path).expect("Could not create save file");
        let writer = BufWriter::new(file);
        serde_json::to_writer_pretty(writer, &serializable_data)
            .expect("Could not serialize data");
    }

    pub fn load_from_file(&mut self, file_path: &str) {
        let file = match File::open(file_path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return, // No file, just start fresh
            Err(e) => panic!("Failed to load file: {}", e),
        };

        let reader = BufReader::new(file);
        let data: SerializableData = match serde_json::from_reader(reader) {
            Ok(data) => data,
            Err(e) if e.is_eof() => return, // Empty file
            Err(e) => panic!("Failed to parse data from file: {}", e),
        };

        // 1. Load all tasks and create a HashMap for easy lookup
        let mut task_map: HashMap<u32, SharedTask> = HashMap::new();
        for task in data.tasks {
            let task_rc = Rc::new(RefCell::new(task));
            task_map.insert(task_rc.borrow().id, task_rc.clone());
            self.all_tasks.push(task_rc);
        }

        // 2. Load all projects and "re-link" tasks
        for sp in data.projects {
            let mut project = Project::new(sp.name);
            for task_id in sp.task_ids {
                if let Some(task_rc) = task_map.get(&task_id) {
                    project.add_task(task_rc.clone());
                }
            }
            self.projects.push(project);
        }
    }
}