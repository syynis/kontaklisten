use printpdf::*;
use serde::Deserialize;
use smallvec::smallvec;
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

fn draw_line(ops: &mut Vec<Op>, x1: f32, y1: f32, x2: f32, y2: f32) {
    ops.push(Op::DrawLine {
        line: Line {
            points: vec![
                LinePoint {
                    p: Point::new(Mm(x1), Mm(y1)),
                    bezier: false,
                },
                LinePoint {
                    p: Point::new(Mm(x2), Mm(y2)),
                    bezier: false,
                },
            ],
            is_closed: false,
        },
    });
}

fn build_pdf_bytes(contacts: &[Contact], font_bytes: &[u8]) -> Result<Vec<u8>, String> {
    // 1. DIN A4 Sheet & 2x5 Business Card Grid Geometry (10 cards per page)
    let a4_w = 210.0;
    let a4_h = 297.0;
    let card_w = 85.0;
    let card_h = 55.0;
    let cols = 2;
    let rows = 5;
    let cards_per_page = cols * rows; // 10 cards

    // Center the 170x275 mm card block on the 210x297 mm A4 page
    let grid_offset_x = (a4_w - (cols as f32 * card_w)) / 2.0; // 20.0 mm
    let grid_offset_y = (a4_h - (rows as f32 * card_h)) / 2.0; // 11.0 mm

    // Inner card layout (mathematically symmetrical top & bottom margins)
    let margin = 2.0;
    let font_size = 5.5;
    let max_rows_per_card = 22;
    let inner_h = card_h - (2.0 * margin); // 51.0 mm
    let row_height = inner_h / (max_rows_per_card as f32); // 2.318 mm per row
    let baseline_offset = 0.65; // Centers 5.5pt text cap-height vertically inside row_height

    let x_name = margin;
    let w_name = 23.0;
    let x_addr = margin + 24.0;
    let w_addr = 40.0;
    let x_phone = margin + 65.0;
    let w_phone = 16.0;

    let face = Face::parse(font_bytes, 0).map_err(|e| e.to_string())?;

    let mut doc = PdfDocument::new("DIN A4 Business Card Sheet (10-up)");
    let mut font_warnings = Vec::new();
    let parsed_font = ParsedFont::from_bytes(font_bytes, 0, &mut font_warnings)
        .ok_or_else(|| "Failed to parse TTF font".to_string())?;
    let font_id = doc.add_font(&parsed_font);

    // Split contacts into card sides of 22 rows each (e.g. 22 = single-sided, 44 = front + back)
    let card_sides: Vec<&[Contact]> = if contacts.is_empty() {
        vec![&[]]
    } else {
        contacts.chunks(max_rows_per_card).collect()
    };

    let mut pages: Vec<PdfPage> = Vec::new();

    // Each A4 page repeats ONE card side across all 10 (2x5) cutout slots
    for side_contacts in card_sides {
        let mut ops: Vec<Op> = Vec::new();

        // Draw full-length dotted separating lines across the entire 2x5 grid
        ops.push(Op::SetOutlineColor {
            col: Color::Rgb(Rgb::new(0.65, 0.65, 0.65, None)), // Subtle medium-light gray
        });
        ops.push(Op::SetOutlineThickness { pt: Pt(0.35) });
        ops.push(Op::SetLineDashPattern {
            dash: LineDashPattern {
                offset: 0.0,
                pattern: smallvec![1.0, 3.0],
            },
        });

        let grid_left = grid_offset_x;
        let grid_right = a4_w - grid_offset_x;
        let grid_bottom = grid_offset_y;
        let grid_top = a4_h - grid_offset_y;
        let overhang = 4.0; // Extend 4 mm into the A4 margins for easy ruler alignment

        // 3 Vertical separating lines (left edge, center divider, right edge)
        for c in 0..=cols {
            let cx = grid_left + (c as f32 * card_w);
            draw_line(
                &mut ops,
                cx,
                grid_bottom - overhang,
                cx,
                grid_top + overhang,
            );
        }

        // 6 Horizontal separating lines (top edge, 4 inner dividers, bottom edge)
        for r in 0..=rows {
            let cy = grid_bottom + (r as f32 * card_h);
            draw_line(
                &mut ops,
                grid_left - overhang,
                cy,
                grid_right + overhang,
                cy,
            );
        }

        // Reset dash pattern to solid in case any subsequent operations use strokes
        ops.push(Op::SetLineDashPattern {
            dash: LineDashPattern::default(),
        });

        // Copy the exact same card across all 10 slots (2 columns x 5 rows)
        for slot_idx in 0..cards_per_page {
            let col = slot_idx % cols;
            let row = slot_idx / cols;

            let card_origin_x = grid_offset_x + (col as f32 * card_w);
            let card_origin_y = a4_h - grid_offset_y - ((row + 1) as f32 * card_h);

            // Top edge of row 0 sits exactly `margin` (2.0 mm) below the top cut line
            let top_content_y = card_origin_y + card_h - margin;

            for (row_idx, contact) in side_contacts.iter().enumerate() {
                // Exact bottom and top Y of this row's bounding box
                let row_top = top_content_y - (row_idx as f32 * row_height);
                let row_bottom = row_top - row_height;
                let text_y = row_bottom + baseline_offset;

                // Zebra striping on odd rows (exact row_bottom to row_top)
                if row_idx % 2 == 1 {
                    let rect_x = card_origin_x + margin - 0.5;
                    let rect_w = card_w - (2.0 * margin) + 1.0;

                    ops.push(Op::SetFillColor {
                        col: Color::Rgb(Rgb::new(0.93, 0.93, 0.93, None)),
                    });
                    ops.push(Op::DrawPolygon {
                        polygon: Polygon {
                            rings: vec![PolygonRing {
                                points: vec![
                                    LinePoint {
                                        p: Point::new(Mm(rect_x), Mm(row_bottom)),
                                        bezier: false,
                                    },
                                    LinePoint {
                                        p: Point::new(Mm(rect_x + rect_w), Mm(row_bottom)),
                                        bezier: false,
                                    },
                                    LinePoint {
                                        p: Point::new(Mm(rect_x + rect_w), Mm(row_top)),
                                        bezier: false,
                                    },
                                    LinePoint {
                                        p: Point::new(Mm(rect_x), Mm(row_top)),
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
                    (
                        card_origin_x + x_name,
                        fit_field(&contact.name, &face, font_size, w_name),
                    ),
                    (
                        card_origin_x + x_addr,
                        fit_field(&contact.address, &face, font_size, w_addr),
                    ),
                    (
                        card_origin_x + x_phone,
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
                        pos: Point::new(Mm(x), Mm(text_y)),
                    });
                    ops.push(Op::ShowText {
                        items: vec![TextItem::Text(text)],
                    });
                    ops.push(Op::EndTextSection);
                }
            }
        }

        pages.push(PdfPage::new(Mm(a4_w), Mm(a4_h), ops));
    }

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
