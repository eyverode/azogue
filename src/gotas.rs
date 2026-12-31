//! Las dos gotas de Azogue: cuando están cerca, un cuello las une.

use comun::egui::{self, Color32, Pos2, Stroke, Vec2};

fn dir(a: f32) -> Vec2 {
    Vec2::angled(a)
}

fn bezier(p: [Pos2; 4], t: f32) -> Pos2 {
    let u = 1.0 - t;
    (p[0].to_vec2() * (u * u * u) + p[1].to_vec2() * (3.0 * u * u * t) + p[2].to_vec2() * (3.0 * u * t * t) + p[3].to_vec2() * (t * t * t)).to_pos2()
}

/// Los dos bordes del cuello, o None si están demasiado lejos (o una dentro de la otra).
pub fn cuello(a: Pos2, ra: f32, b: Pos2, rb: f32) -> Option<[[Pos2; 4]; 2]> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let d = a.distance(b);
    if d > ra + rb * 2.4 || d <= (ra - rb).abs() || ra <= 0.0 || rb <= 0.0 {
        return None;
    }
    let (u1, u2) = if d < ra + rb {
        (((ra * ra + d * d - rb * rb) / (2.0 * ra * d)).clamp(-1.0, 1.0).acos(), ((rb * rb + d * d - ra * ra) / (2.0 * rb * d)).clamp(-1.0, 1.0).acos())
    } else {
        (0.0, 0.0)
    };
    let eje = (b - a).angle();
    let max = ((ra - rb) / d).clamp(-1.0, 1.0).acos();
    let v = 0.5;
    let (a1, a2) = (eje + u1 + (max - u1) * v, eje - u1 - (max - u1) * v);
    let (b1, b2) = (eje + PI - u2 - (PI - u2 - max) * v, eje - PI + u2 + (PI - u2 - max) * v);
    let (p1, p2, q1, q2) = (a + dir(a1) * ra, a + dir(a2) * ra, b + dir(b1) * rb, b + dir(b2) * rb);
    let h = (v * 2.4f32).min(p1.distance(q1) / (ra + rb)) * (d * 2.0 / (ra + rb)).min(1.0);
    Some([
        [p1, p1 + dir(a1 - FRAC_PI_2) * ra * h, q1 + dir(b1 + FRAC_PI_2) * rb * h, q1],
        [p2, p2 + dir(a2 + FRAC_PI_2) * ra * h, q2 + dir(b2 - FRAC_PI_2) * rb * h, q2],
    ])
}

pub fn pintar(pintor: &egui::Painter, a: Pos2, ra: f32, b: Pos2, rb: f32, color: Color32) {
    pintor.circle_filled(a, ra, color);
    pintor.circle_filled(b, rb, color);
    let Some([arriba, abajo]) = cuello(a, ra, b, rb) else { return };
    const N: u32 = 16;
    let mut m = egui::Mesh::default();
    let mut bordes = [vec![], vec![]];
    for i in 0..=N {
        let t = i as f32 / N as f32;
        for (k, c) in [arriba, abajo].into_iter().enumerate() {
            let q = bezier(c, t);
            bordes[k].push(q);
            m.colored_vertex(q, color);
        }
        if i > 0 {
            let j = i * 2;
            m.add_triangle(j - 2, j - 1, j);
            m.add_triangle(j - 1, j + 1, j);
        }
    }
    pintor.add(m);
    // el trazo fino suaviza el borde de la malla
    for b in bordes {
        pintor.add(egui::Shape::line(b, Stroke::new(1.0, color)));
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use comun::egui::pos2;

    #[test]
    fn solo_se_unen_cerca() {
        assert!(cuello(pos2(0.0, 0.0), 30.0, pos2(200.0, 0.0), 10.0).is_none());
        assert!(cuello(pos2(0.0, 0.0), 30.0, pos2(5.0, 0.0), 10.0).is_none(), "una dentro de la otra");
        let c = cuello(pos2(0.0, 0.0), 30.0, pos2(45.0, 0.0), 10.0).unwrap();
        assert!(c.iter().flatten().all(|p| p.x.is_finite() && p.y.is_finite()));
        // los dos bordes son simétricos respecto al eje
        assert!((c[0][0].y + c[1][0].y).abs() < 0.01);
    }
}
