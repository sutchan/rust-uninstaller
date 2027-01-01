// 临时探针：仅 eframe 空骨架，用于隔离崩溃来源
fn main() -> eframe::Result<()> {
    struct P;
    impl eframe::App for P {
        fn ui(&mut self, ui: &mut egui::Ui, _f: &mut eframe::Frame) {
            ui.label("hello probe");
        }
    }
    eframe::run_native(
        "probe",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(P))),
    )
}
