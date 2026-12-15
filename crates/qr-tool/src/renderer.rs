use qrcode::{QrCode, Color};

pub fn render(qr: &QrCode, inverted: bool) -> Vec<String> {
    let width = qr.width();
    let mut rows: Vec<String> = Vec::new();

    for y in (0..width).step_by(2) {
        let mut row = String::new();

        for x in 0..width {
            let mut top = qr[(x, y)];

            let mut bottom = if y + 1 < width {
                qr[(x, y + 1)]
            } else {
                Color::Light
            };

            if inverted {
                top = match top {
                    Color::Dark => Color::Light,
                    Color::Light => Color::Dark,
                };

                bottom = match bottom {
                    Color::Dark => Color::Light,
                    Color::Light => Color::Dark,
                };
            }

            let ch = match (top, bottom) {
                (Color::Dark, Color::Dark)   => '█',
                (Color::Dark, Color::Light)  => '▀',
                (Color::Light, Color::Dark)  => '▄',
                (Color::Light, Color::Light) => ' ',
            };

            row.push(ch);
        }

        rows.push(row);
    }

    rows
}