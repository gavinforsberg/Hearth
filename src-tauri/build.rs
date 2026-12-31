fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=../updates/Updater.cs");
        println!("cargo:rerun-if-changed=../updates/public.xml");
        println!("cargo:rerun-if-changed=../updates/app.json");
        let status = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", "../updates/release.ps1", "Build"])
            .status().expect("compile Windows updater");
        assert!(status.success(), "Windows updater failed to compile");
    }
    tauri_build::build()
}
