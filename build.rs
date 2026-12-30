fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("resources/gospel.ico");
        res.set("ProductName", "HymnOS");
        res.set(
            "FileDescription",
            "A fullscreen hymn display application for churches and congregations",
        );
        if let Err(err) = res.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}
