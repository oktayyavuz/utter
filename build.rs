use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let mut m = QmlModule::new("utter");
    let mut l: Vec<_> = std::fs::read_dir("arayuz").unwrap().map(|d| d.unwrap().file_name().into_string().unwrap()).filter(|d| d.ends_with(".qml")).collect();
    l.sort();
    println!("cargo::rerun-if-changed=arayuz");
    for d in l { m = m.qml_file(QmlFile::from(format!("arayuz/{d}")).singleton(d == "Tema.qml")); }
    CxxQtBuilder::new_qml_module(m).qrc_resources(["Onest_500Medium.ttf", "Onest_600SemiBold.ttf", "Onest_700Bold.ttf"].map(|y| format!("arayuz/yazi/{y}"))).file("src/kopru.rs").build();
}
