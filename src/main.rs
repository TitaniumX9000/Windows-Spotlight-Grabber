use std::{env, fs, io, path::PathBuf};

fn main() {
    let appdata_path = match env::var("LOCALAPPDATA"){
        Ok(val) => val,
        Err(e) => {
            println!("Error accessing %LOCALAPPDATA%: {}", e);
            return;
        }
    };
    let user_path = match env::var("USERPROFILE") {
        Ok(val) => val,
        Err(e) => {
            println!("Error accessing %USERPROFILE%: {}", e);
            return;
        }
    };
    let mut source = PathBuf::from(appdata_path);
    let mut target = PathBuf::from(user_path);
    source.push(r"Packages\Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy\LocalState\Assets");
    target.push(r"Desktop\Spotlight");

    let mut default_folder_modified = false;
    
    let mut default_folder = target;
    let mut cwd: PathBuf = PathBuf::new();
    let cwd_access = match env::current_exe(){
        Ok(val) => {
            cwd = PathBuf::from(val.parent().unwrap());
            true
        },
        Err(_) => {
            println!("Permission denied. Using default destination.");
            false
        }
    };
    if cwd_access{
        default_folder_modified = match fs::read_to_string(&cwd.join("grabber_default.txt")){
            Ok(val)=>{
                default_folder = PathBuf::from(val.trim());
                true
            },
            Err(_)=>false
        };
    }


    println!("Current destination: {}", &default_folder.display());
    println!("Input 'm' to modify it or any other key to use the default/current.");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input = input.trim().to_string();
    if input == "m"{
        println!("Input the new destination path enclosed in double quotes:");
        input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        default_folder = PathBuf::from(input.trim().trim_matches('"'));
        match fs::write(cwd.join("grabber_default.txt"), String::from(default_folder.to_string_lossy())){
            Ok(_)=>{
                println!("Default path updated. (Saved to grabber_default.txt)")
            },
            Err(e)=>{
                println!("Failed to save configuration: {}", &e)
            }
        };
    } else {
        if default_folder_modified{
            println!("Using modified default folder.");
        } else {
            println!("Using default folder on desktop named Spotlight.");
        }
    }

    fs::create_dir_all(&default_folder).expect("Unable to create this folder. Permission error.");
    let entries = match fs::read_dir(source) {
        Ok(val) => val,
        Err(e) => {
            println!("Error accessing Windows Spotlight folder: {}", e);
            return;
        }
    };
    for entry in entries{
        let entry = match entry{
            Ok(val) => val,
            Err(e) => {
                println!("Error accessing one of the files: {}", e);
                continue;
            }
        };
        let file_path = entry.path();
        let size = match entry.metadata(){
            Ok(val) => val.len(),
            Err(e) => {
                println!{"Error accessing metadata of one of the files: {}", e};
                continue;
            }
        };
        if size < 150*1024 { continue; }
        let mut dest_path = default_folder.clone();
        dest_path.push(format!("{}.jpg", entry.file_name().to_string_lossy()));

        if dest_path.exists() {
            println!("Skipping duplicate file.");
            continue;
        }

        match fs::copy(file_path, dest_path){
            Ok(_) => continue,
            Err(e) => {
                println!("Error copying one of the files: {}", e);
                continue;
            }
        };
    }
    println!("All Spotlight images copied.\nPress 'Enter' to exit.");
    let mut foo = String::new();
    io::stdin().read_line(&mut foo).expect("Exit.");
}
