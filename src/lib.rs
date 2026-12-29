use printpdf::*;
use serde::Deserialize;
use ttf_parser::Face;
use wasm_bindgen::prelude::*;

const FONT_BYTES: &[u8] = include_bytes!("../assets/RobotoCondensed-Regular.ttf");

#[derive(Debug, Deserialize)]
struct Contact {
    name: String,
    address: String,
    phone: String,
}

fn measure_width_mm(text: &str, face: &Face, font_size_pt: f32) -> f32 {
    let units_per_em = face.units_per_em() as f32;
    let total_units: u32 = text
        .chars()
        .filter_map(|c| face.glyph_index(c))
        .filter_map(|gid| face.glyph_hor_advance(gid))
        .map(|adv| adv as u32)
        .sum();

    let width_pt = (total_units as f32 / units_per_em) * font_size_pt;
    width_pt * 0.352778
}

fn fit_field(text: &str, face: &Face, font_size_pt: f32, max_width_mm: f32) -> String {
    let mut s = text.to_string();
    while measure_width_mm(&s, face, font_size_pt) > max_width_mm && s.chars().count() > 2 {
        s.pop();
    }
    s
}

fn build_pdf_bytes(contacts: &[Contact], font_bytes: &[u8]) -> Result<Vec<u8>, String> {
    let card_w = 85.0;
    let card_h = 55.0;
    let margin = 2.0;
    let font_size = 5.5;
    let row_height = 2.25;

    let x_name = margin;
    let w_name = 23.0;
    let x_addr = margin + 24.0;
    let w_addr = 40.0;
    let x_phone = margin + 65.0;
    let w_phone = 16.0;

    let face = Face::parse(font_bytes, 0).map_err(|e| e.to_string())?;

    let mut doc = PdfDocument::new("High-Density Business Card");
    let mut font_warnings = Vec::new();
    let parsed_font = ParsedFont::from_bytes(font_bytes, 0, &mut font_warnings)
        .ok_or_else(|| "Failed to parse TTF font".to_string())?;
    let font_id = doc.add_font(&parsed_font);

    let mut pages: Vec<PdfPage> = Vec::new();
    let mut ops: Vec<Op> = Vec::new();
    let mut y = card_h - margin - 1.8;
    let mut row_idx = 0;

    for contact in contacts {
        if y < margin {
            pages.push(PdfPage::new(Mm(card_w), Mm(card_h), ops));
            ops = Vec::new();
            y = card_h - margin - 1.8;
            row_idx = 0;
        }

        // Zebra striping on odd rows
        if row_idx % 2 == 1 {
            let rect_x = margin - 0.5;
            let rect_w = card_w - (2.0 * margin) + 1.0;
            let rect_y = y - 0.55;

            ops.push(Op::SetFillColor {
                col: Color::Rgb(Rgb::new(0.93, 0.93, 0.93, None)),
            });
            ops.push(Op::DrawPolygon {
                polygon: Polygon {
                    rings: vec![PolygonRing {
                        points: vec![
                            LinePoint {
                                p: Point::new(Mm(rect_x), Mm(rect_y)),
                                bezier: false,
                            },
                            LinePoint {
                                p: Point::new(Mm(rect_x + rect_w), Mm(rect_y)),
                                bezier: false,
                            },
                            LinePoint {
                                p: Point::new(Mm(rect_x + rect_w), Mm(rect_y + row_height)),
                                bezier: false,
                            },
                            LinePoint {
                                p: Point::new(Mm(rect_x), Mm(rect_y + row_height)),
                                bezier: false,
                            },
                        ],
                    }],
                    mode: PaintMode::Fill,
                    winding_order: WindingOrder::NonZero,
                },
            });
            ops.push(Op::SetFillColor {
                col: Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)),
            });
        }

        let fields = [
            (x_name, fit_field(&contact.name, &face, font_size, w_name)),
            (
                x_addr,
                fit_field(&contact.address, &face, font_size, w_addr),
            ),
            (
                x_phone,
                fit_field(&contact.phone, &face, font_size, w_phone),
            ),
        ];

        for (x, text) in fields {
            ops.push(Op::StartTextSection);
            ops.push(Op::SetFont {
                font: PdfFontHandle::External(font_id.clone()),
                size: Pt(font_size),
            });
            ops.push(Op::SetTextCursor {
                pos: Point::new(Mm(x), Mm(y)),
            });
            ops.push(Op::ShowText {
                items: vec![TextItem::Text(text)],
            });
            ops.push(Op::EndTextSection);
        }

        y -= row_height;
        row_idx += 1;
    }

    pages.push(PdfPage::new(Mm(card_w), Mm(card_h), ops));

    let mut save_warnings = Vec::new();
    Ok(doc
        .with_pages(pages)
        .save(&PdfSaveOptions::default(), &mut save_warnings))
}

#[wasm_bindgen]
pub fn generate_card_pdf(csv_input: &str) -> Result<Vec<u8>, JsValue> {
    let mut rdr = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(csv_input.as_bytes());

    let mut contacts = Vec::new();
    for result in rdr.deserialize() {
        let record: Contact = result.map_err(|e| JsValue::from_str(&e.to_string()))?;
        contacts.push(record);
    }

    build_pdf_bytes(&contacts, FONT_BYTES).map_err(|e| JsValue::from_str(&e))
}
