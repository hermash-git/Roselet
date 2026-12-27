//! Icône et nom affichés par Windows pour `roselet.exe` (Explorateur, barre des tâches,
//! Gestionnaire des tâches). Rien à faire ailleurs, ni quand Windows n'est que la cible : il
//! faut le compilateur de ressources de Windows.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(windows)]
    {
        const ICON: &str = "assets/icons/roselet.ico";
        println!("cargo:rerun-if-changed={ICON}");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon(ICON)
            .set("ProductName", "Roselet")
            .set("FileDescription", "Roselet");
        if let Err(error) = resource.compile() {
            panic!("icône de l'exécutable Windows : {error}");
        }
    }
}
