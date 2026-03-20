use deterministic_rand::{rngs::OsRng, RngCore};
use nix::mount::{mount, MsFlags};

enum BindTypes {
    RO,
    RW,
    RWX
}

/// `SPContainer` defines the data structure behind Septum Piercer's containers.
/// Through this structure we create and manage containers.
///
/// # Examples
///
/// Creating an instance with a random name:
///
/// ```no_run
/// let container = SPContainer::create();
/// ```
///
/// Create instance with a given container name:
///
/// ```no_run
/// let container = SPContainer::new("my_container");
/// ```
///
/// Binding read-write-execute mount to the container:
///
/// ```no_run
/// container.rwx_bind("/bin", "/cbin");
/// ```
///
/// Running container with given command (executable must be present in the container's namespace):
///
/// ```no_run
/// container.run("/cbin/bash");
/// ```
pub(crate) struct SPContainer {

    /// Name of a given 
    name: String,
    root: String,
    detached: bool,
    ro_binds: std::collections::HashMap<String, String>,
    rw_binds: std::collections::HashMap<String, String>,
    rwx_binds: std::collections::HashMap<String, String>,
}

impl SPContainer {

    /// Creates container with randomly generated name.
    pub fn create() -> Self {
        let root_dir: &str = "/tmp";
        let mut name: String = format!("{}", OsRng.next_u64());

        while std::path::Path::new(&format!("{}/{}", root_dir, name)).exists() {
            name = format!("{}", OsRng.next_u64());            
        }

        Self {
            name: name.clone(),
            root: format!("{}/{}", root_dir, name),
            detached: false,
            ro_binds: std::collections::HashMap::<String,String>::new(),
            rw_binds: std::collections::HashMap::<String,String>::new(),
            rwx_binds: std::collections::HashMap::<String,String>::new(),
        }        
    }

    /// Creates a new container with given name.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            root: format!("/tmp/{name}"),
            detached: false,
            ro_binds: std::collections::HashMap::<String,String>::new(),
            rw_binds: std::collections::HashMap::<String,String>::new(),
            rwx_binds: std::collections::HashMap::<String,String>::new(),
        }        
    }

    fn _bind(self: &mut Self, bind_type: BindTypes, host_path: String, container_path: String) {
        match bind_type {
            BindTypes::RO  => self.ro_binds.insert(host_path, container_path),
            BindTypes::RW  => self.rw_binds.insert(host_path, container_path),
            BindTypes::RWX => self.rwx_binds.insert(host_path, container_path),
        };
    }

    fn create_root(self: &Self) -> Result<(), Box<dyn std::error::Error>> {
        println!("{}", self.root.clone());
        std::fs::create_dir(self.root.clone())?;
        Ok(())
    }

    pub fn mount_all(self: &Self) -> Result<(), Box<dyn std::error::Error>> {
        self.create_root()?;
        self.mount_ro_binds()?;
        self.mount_rw_binds()?;
        self.mount_rwx_binds()?;
        Ok(())
    }

    fn mount_ro_binds(self: &Self) -> Result<(), Box<dyn std::error::Error>> {
        for (host_path, container_path) in self.ro_binds.clone() {
            println!("RO MOUNT {} -> {}{}",host_path.clone(),  self.root.clone(), container_path.clone()); 
            std::fs::create_dir(format!("{}{}", self.root.clone(), container_path).as_str())?;
            mount(
              Some(host_path.as_str()),
              format!("{}{}", self.root.clone(), container_path).as_str(),
              Some("bind"),
              MsFlags::MS_BIND | MsFlags::MS_RDONLY,
              None::<&str>,
            )?;
        }
        Ok(())
    }

    pub fn ro_bind(self: &mut Self, host_path: String, container_path: String) {
        self._bind(BindTypes::RO, host_path, container_path); 
    }

    fn mount_rw_binds(self: &Self) -> Result<(), Box<dyn std::error::Error>> {
        for (host_path, container_path) in self.rw_binds.clone() {
            mount(
              Some(host_path.as_str()),
              format!("{}{}", self.root.clone(), container_path).as_str(),
              Some("bind"),
              MsFlags::MS_BIND,
              None::<&str>,
            )?;
        }
        Ok(())
    }
    
    pub fn rw_bind(self: &mut Self, host_path: String, container_path: String) {
        self._bind(BindTypes::RW, host_path, container_path); 
    }

    fn mount_rwx_binds(self: &Self) -> Result<(), Box<dyn std::error::Error>> {
        self.mount_rw_binds()?;
        Ok(())
    }
    
    pub fn rwx_bind(self: &mut Self, host_path: String, container_path: String) {
        self._bind(BindTypes::RWX, host_path, container_path); 
    }

    pub fn run(self: &Self) {
        todo!()
    }

    pub fn detach(self: &mut Self) {
        self.detached = true;    
    }
    
    /// Getter function for container name.
    pub fn get_name(self: &Self) -> String {
        self.name.clone()
    }
    
    /// Getter function for container path on the host.
    pub fn get_container_path(self: &Self) -> String {
        self.root.clone()
    }

    /// Getter function for container detached.
    pub fn get_detached(self: &Self) -> bool {
        self.detached
    }

    /// Getter for ro_binds mapping.
    pub fn get_ro_binds(self: &Self) -> std::collections::HashMap<String, String> {
        self.ro_binds.clone()
    }
    
    /// Getter for rw_binds mapping.
    pub fn get_rw_binds(self: &Self) -> std::collections::HashMap<String, String> {
        self.rw_binds.clone()
    }
    
    /// Getter for rwx_binds mapping.
    pub fn get_rwx_binds(self: &Self) -> std::collections::HashMap<String, String> {
        self.rwx_binds.clone()
    }
} 
