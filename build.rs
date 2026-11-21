// Incrusta el icono y los datos del producto en el .exe (Explorador, barra de tareas, Alt+Tab, Administrador de tareas).
// Si el compilador de recursos de Windows (rc.exe, del Windows SDK) no está disponible, la compilación sigue
// y el programa funciona igual, solo que sin icono propio.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set("ProductName", "Basureador")
        .set("FileDescription", "Basureador")
        .set("OriginalFilename", "basureador.exe");
    if let Err(e) = res.compile() {
        println!("cargo:warning=no se pudo incrustar el icono: {e}");
    }
}
