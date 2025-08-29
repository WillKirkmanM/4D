use eframe::{egui, epaint::Stroke};
use glam::{Mat4, Vec3, Vec4};

const VIEWING_DISTANCE: f32 = 2.0;

struct TesseractVisualiser {
    // Rotation angles for the 6 principal planes in 4D space.
    angles: [f32; 6], // [xy, xz, yz, xw, yw, zw]
}

impl Default for TesseractVisualiser {
    fn default() -> Self {
        Self {
            angles: [0.0; 6],
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "4D Tesseract Visualiser",
        options,
        Box::new(|_cc| Ok(Box::<TesseractVisualiser>::default())),
    )
}

impl eframe::App for TesseractVisualiser {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let time_delta = ctx.input(|i| i.unstable_dt);
        let rotation_speed = 0.5;
        let delta = rotation_speed * time_delta;

        ctx.input(|i| {
            if i.key_down(egui::Key::Q) { self.angles[0] += delta; }
            if i.key_down(egui::Key::A) { self.angles[0] -= delta; }
            if i.key_down(egui::Key::W) { self.angles[1] += delta; }
            if i.key_down(egui::Key::S) { self.angles[1] -= delta; }
            if i.key_down(egui::Key::E) { self.angles[2] += delta; }
            if i.key_down(egui::Key::D) { self.angles[2] -= delta; }
            if i.key_down(egui::Key::R) { self.angles[3] += delta; }
            if i.key_down(egui::Key::F) { self.angles[3] -= delta; }
            if i.key_down(egui::Key::T) { self.angles[4] += delta; }
            if i.key_down(egui::Key::G) { self.angles[4] -= delta; }
            if i.key_down(egui::Key::Y) { self.angles[5] += delta; }
            if i.key_down(egui::Key::H) { self.angles[5] -= delta; }
        });

        let vertices_4d: [Vec4; 16] = [
            Vec4::new(-1., -1., -1., -1.), Vec4::new(1., -1., -1., -1.),
            Vec4::new(1., 1., -1., -1.), Vec4::new(-1., 1., -1., -1.),
            Vec4::new(-1., -1., 1., -1.), Vec4::new(1., -1., 1., -1.),
            Vec4::new(1., 1., 1., -1.), Vec4::new(-1., 1., 1., -1.),
            Vec4::new(-1., -1., -1., 1.), Vec4::new(1., -1., -1., 1.),
            Vec4::new(1., 1., -1., 1.), Vec4::new(-1., 1., -1., 1.),
            Vec4::new(-1., -1., 1., 1.), Vec4::new(1., -1., 1., 1.),
            Vec4::new(1., 1., 1., 1.), Vec4::new(-1., 1., 1., 1.),
        ];
        let edges: [(usize, usize); 32] = [
            (0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(8,9),(9,10),(10,11),(11,8),
            (12,13),(13,14),(14,15),(15,12),(0,4),(1,5),(2,6),(3,7),(8,12),(9,13),(10,14),
            (11,15),(0,8),(1,9),(2,10),(3,11),(4,12),(5,13),(6,14),(7,15),
        ];

        let rot_matrices: [Mat4; 6] = [
            Mat4::from_rotation_z(self.angles[0]), // XY
            Mat4::from_rotation_y(self.angles[1]), // XZ
            Mat4::from_rotation_x(self.angles[2]), // YZ
            Mat4::from_cols(Vec4::new(self.angles[3].cos(), 0., 0., self.angles[3].sin()), Vec4::Y, Vec4::Z, Vec4::new(-self.angles[3].sin(), 0., 0., self.angles[3].cos())), // XW
            Mat4::from_cols(Vec4::X, Vec4::new(0., self.angles[4].cos(), 0., -self.angles[4].sin()), Vec4::Z, Vec4::new(0., self.angles[4].sin(), 0., self.angles[4].cos())), // YW
            Mat4::from_cols(Vec4::X, Vec4::Y, Vec4::new(0., 0., self.angles[5].cos(), -self.angles[5].sin()), Vec4::new(0., 0., self.angles[5].sin(), self.angles[5].cos())), // ZW
        ];
        let transform_matrix = rot_matrices.into_iter().product::<Mat4>();

        // Apply rotation and project to 3D
        let projected_points: Vec<Vec3> = vertices_4d.iter()
            .map(|&v| {
                let rotated = transform_matrix * v;
                let w = 1.0 / (VIEWING_DISTANCE - rotated.w);
                Vec3::new(rotated.x * w, rotated.y * w, rotated.z * w)
            })
            .collect();
        
        egui::CentralPanel::default().show(ctx, |ui| {
            let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
            
            let rect = response.rect;
            let center = rect.center();
            let scale = rect.height().min(rect.width()) * 0.4; // Scale by 40% of the smallest dimension

            // Draw the edges
            for &(start_idx, end_idx) in &edges {
                let p1 = projected_points[start_idx];
                let p2 = projected_points[end_idx];

                let screen_p1 = egui::pos2(center.x + p1.x * scale, center.y - p1.y * scale); // Y is inverted in screen space
                let screen_p2 = egui::pos2(center.x + p2.x * scale, center.y - p2.y * scale);

                painter.line_segment([screen_p1, screen_p2], Stroke::new(1.5, egui::Color32::WHITE));
            }

            // Draw instructions text over the Visualiser
            painter.text(
                rect.left_top() + egui::vec2(10.0, 10.0),
                egui::Align2::LEFT_TOP,
                "Controls:\n\
                 XY: Q/A   XZ: W/S   YZ: E/D\n\
                 XW: R/F   YW: T/G   ZW: Y/H",
                egui::FontId::proportional(16.0),
                egui::Color32::LIGHT_GRAY,
            );
        });

        // Request a new frame to keep the animation going.
        ctx.request_repaint();
    }
}