//! Print-only layout. Values come directly from the receipt snapshot.
use super::receipts::Receipt;
use crate::error::ApiError;
use genpdf::{Context, Element, Mm, Position, RenderResult, Size, fonts, style};
use lopdf::{Dictionary, Document as Pdf, Object, Stream, dictionary};

mod raster;
pub(super) use raster::render_png;

const SIDE_MARGIN: f64 = 4.5;
const WIDTH: f64 = 80.0 - 2.0 * SIDE_MARGIN;
const MAX_CONTENT: f64 = 228.0;
const CANVAS_HEIGHT: f64 = 240.0;
const PT_PER_MM: f64 = 72.0 / 25.4;
const LOGO_SIZE: f64 = 20.0;
const LOGO_TOP: f64 = 6.0;
const PAGE_EXTRA_HEIGHT: f64 = 11.0; // 5 mm top margin + 6 mm bottom padding
const LOGO: &[u8] = include_bytes!("../../assets/receipt/hsi-logo-thermal.gray");
const LOGO_PIXELS: i64 = 384;

fn family() -> Result<fonts::FontFamily<fonts::FontData>, ApiError> {
    let regular = || {
        fonts::FontData::new(
            include_bytes!("../../assets/fonts/Geist-Regular.ttf").to_vec(),
            None,
        )
        .map_err(|_| ApiError::internal())
    };
    let bold = fonts::FontData::new(
        include_bytes!("../../assets/fonts/Geist-Bold.ttf").to_vec(),
        None,
    )
    .map_err(|_| ApiError::internal())?;
    Ok(fonts::FontFamily {
        regular: regular()?,
        bold_italic: bold.clone(),
        bold,
        italic: regular()?,
    })
}

fn text_style(size: u8, bold: bool) -> style::Style {
    let style = style::Style::new().with_font_size(size);
    if bold { style.bold() } else { style }
}

#[derive(Default)]
struct Page {
    marks: Vec<Mark>,
    height: f64,
}

enum Mark {
    Text {
        x: f64,
        y: f64,
        text: String,
        size: u8,
        bold: bool,
    },
    Rule {
        y: f64,
    },
}

struct Layout {
    fonts: fonts::FontCache,
    pages: Vec<Page>,
}

impl Layout {
    fn new() -> Result<Self, ApiError> {
        Ok(Self {
            fonts: fonts::FontCache::new(family()?),
            pages: vec![Page::default()],
        })
    }

    fn page(&mut self) -> &mut Page {
        self.pages.last_mut().expect("layout always has a page")
    }

    fn space(&mut self, height: f64) {
        if self.page().height + height > MAX_CONTENT {
            self.pages.push(Page::default());
        }
    }

    fn width(&self, text: &str, style: style::Style) -> f64 {
        f64::from(
            style
                .font(&self.fonts)
                .str_width(&self.fonts, text, style.font_size()),
        )
    }

    // Break unspaced references and long words at character boundaries as well.
    fn wrap(&self, text: &str, style: style::Style) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        for ch in text.chars() {
            if ch == '\n' {
                lines.push(std::mem::take(&mut line));
                continue;
            }
            line.push(ch);
            if self.width(&line, style) > WIDTH {
                let last = line.len() - ch.len_utf8();
                let split = line[..last]
                    .char_indices()
                    .filter(|(_, c)| c.is_whitespace())
                    .map(|(i, c)| i + c.len_utf8())
                    .next_back()
                    .unwrap_or(last);
                let remainder = line.split_off(split);
                lines.push(std::mem::replace(&mut line, remainder));
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    fn line_height(style: style::Style) -> f64 {
        f64::from(style.font_size()) * 25.4 / 72.0 * 1.5
    }

    fn line(&mut self, text: String, style: style::Style, align: genpdf::Alignment) {
        let height = Self::line_height(style);
        self.space(height);
        let x = match align {
            genpdf::Alignment::Left => 0.0,
            genpdf::Alignment::Center => (WIDTH - self.width(&text, style)) / 2.0,
            genpdf::Alignment::Right => WIDTH - self.width(&text, style),
        }
        .max(0.0);
        let page = self.page();
        page.marks.push(Mark::Text {
            x,
            y: page.height,
            text,
            size: style.font_size(),
            bold: style.is_bold(),
        });
        page.height += height;
    }

    fn paragraph(&mut self, text: &str, style: style::Style, align: genpdf::Alignment) {
        for line in self.wrap(text, style) {
            self.line(line, style, align);
        }
    }

    fn gap(&mut self, height: f64) {
        if self.page().height + height <= MAX_CONTENT {
            self.page().height += height;
        }
    }

    fn rule(&mut self) {
        self.space(3.0);
        let page = self.page();
        page.marks.push(Mark::Rule {
            y: page.height + 1.5,
        });
        page.height += 3.0;
    }

    fn pair(&mut self, label: &str, value: &str, style: style::Style) {
        let value_width = self.width(value, style);
        if self.width(label, style) + value_width + 3.0 <= WIDTH {
            let height = Self::line_height(style);
            self.space(height);
            let page = self.page();
            let y = page.height;
            page.marks.push(Mark::Text {
                x: 0.0,
                y,
                text: label.into(),
                size: style.font_size(),
                bold: style.is_bold(),
            });
            page.marks.push(Mark::Text {
                x: WIDTH - value_width,
                y,
                text: value.into(),
                size: style.font_size(),
                bold: style.is_bold(),
            });
            page.height += height;
        } else {
            self.paragraph(label, style, genpdf::Alignment::Left);
            self.paragraph(value, style, genpdf::Alignment::Right);
        }
    }

    // References share a label column when they fit. Long identifiers use
    // the full printable width on subsequent lines.
    fn reference(&mut self, label: &str, value: &str, style: style::Style) {
        let column = 10.7;
        if self.width(label, style) + 0.3 <= column
            && !value.contains('\n')
            && column + self.width(value, style) <= WIDTH
        {
            let height = Self::line_height(style);
            self.space(height);
            let page = self.page();
            let y = page.height;
            for (x, text) in [(0.0, label), (column, value)] {
                page.marks.push(Mark::Text {
                    x,
                    y,
                    text: text.into(),
                    size: style.font_size(),
                    bold: style.is_bold(),
                });
            }
            page.height += height;
        } else {
            self.paragraph(label, style, genpdf::Alignment::Left);
            self.paragraph(value, style, genpdf::Alignment::Left);
        }
    }

    // Set the volume after the final name line when there is room.
    fn scent(&mut self, name: &str, volume: i32) {
        let strong = text_style(11, true);
        let small = text_style(9, false);
        let mut lines = self.wrap(name, strong);
        let last = lines.pop().unwrap_or_default();
        for line in lines {
            self.line(line, strong, genpdf::Alignment::Left);
        }
        let volume = format!(" · {volume} mL");
        let name_width = self.width(&last, strong);
        if name_width + self.width(&volume, small) <= WIDTH {
            let height = Self::line_height(strong);
            self.space(height);
            let page = self.page();
            let y = page.height;
            for (x, text, style) in [(0.0, last, strong), (name_width, volume, small)] {
                page.marks.push(Mark::Text {
                    x,
                    y: y + f64::from(11 - style.font_size()) * 25.4 / 72.0,
                    text,
                    size: style.font_size(),
                    bold: style.is_bold(),
                });
            }
            page.height += height;
        } else {
            self.line(last, strong, genpdf::Alignment::Left);
            self.paragraph(
                volume.trim_start_matches(" · "),
                small,
                genpdf::Alignment::Left,
            );
        }
    }
}

fn money(value: rust_decimal::Decimal) -> String {
    format!("₱{value:.2}")
}

fn plan(r: &Receipt) -> Result<Vec<Page>, ApiError> {
    use genpdf::Alignment::{Center, Left};
    let mut l = Layout::new()?;
    let normal = text_style(10, false);
    let small = text_style(9, false);
    let reference = text_style(8, false);
    l.page().height = 24.0; // reserved for the embedded logo
    l.paragraph(&r.display.business_name, text_style(13, true), Center);
    l.paragraph("SALES ACKNOWLEDGMENT", small, Center);
    for contact in [
        &r.display.address,
        &r.display.contact_email,
        &r.display.contact_number,
    ]
    .into_iter()
    .flatten()
    {
        l.paragraph(contact, small, Center);
    }
    if r.status == "voided" {
        l.gap(1.0);
        l.paragraph("VOIDED", text_style(13, true), Center);
    }
    l.gap(2.5);
    l.rule();
    for (label, value) in [
        ("Receipt", r.reference.as_str()),
        ("Sale", r.sale_reference.as_str()),
    ] {
        l.reference(label, value, reference);
    }
    let manila = r.completed_at + chrono::Duration::hours(8);
    l.pair("Date", &manila.format("%b %d, %Y").to_string(), small);
    l.pair("Time", &manila.format("%-I:%M %p").to_string(), small);
    l.gap(2.5);
    l.rule();
    l.paragraph("Scent Purchases", normal.bold(), Left);
    l.gap(1.5);
    for (index, item) in r.items.iter().enumerate() {
        if index > 0 {
            l.gap(4.0);
        }
        let estimate = l.wrap(&item.name, text_style(11, true)).len() as f64
            * Layout::line_height(text_style(11, true))
            + Layout::line_height(small)
            + 1.5
            + Layout::line_height(normal);
        if estimate <= MAX_CONTENT {
            l.space(estimate);
        }
        l.scent(&item.name, item.volume_ml);
        l.gap(1.5);
        l.pair(
            &format!("{} × {}", item.quantity, money(item.unit_price)),
            &money(item.subtotal),
            normal,
        );
    }
    l.gap(2.0);
    l.rule();
    l.pair("Subtotal", &money(r.subtotal), normal);
    l.pair("Discount", &money(r.discount), normal);
    l.gap(1.5);
    l.rule();
    l.gap(1.5);
    l.pair("TOTAL", &money(r.total), text_style(15, true));
    l.gap(3.0);
    let method = match r.payment_method.as_str() {
        "cash" => "Cash".to_owned(),
        "gcash" => "GCash".to_owned(),
        "bank" => "Bank transfer".to_owned(),
        other => other.to_owned(),
    };
    l.pair("Payment", &method, small);
    if let Some(v) = r.amount_received {
        l.pair("Received", &money(v), small);
    }
    if let Some(v) = r.change_amount {
        l.pair("Change", &money(v), small);
    }
    if let Some(v) = &r.payment_reference {
        l.paragraph("Payment reference", small, Left);
        l.paragraph(v, small, Left);
    }
    l.gap(5.0);
    let footer = r
        .display
        .footer
        .as_deref()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or("Thank you for your purchase!");
    l.paragraph(footer, small, Center);
    Ok(l.pages)
}

// genpdf provides the embedded fonts and text rendering. Each planned page is
// indivisible, so short item groups never get split by the PDF library.
struct PageElement(Page);

impl Element for PageElement {
    fn render(
        &mut self,
        context: &Context,
        area: genpdf::render::Area<'_>,
        _style: style::Style,
    ) -> Result<RenderResult, genpdf::error::Error> {
        let height = Mm::from(self.0.height as f32);
        if height > area.size().height {
            return Ok(RenderResult {
                has_more: true,
                ..RenderResult::default()
            });
        }
        for mark in &self.0.marks {
            match mark {
                Mark::Text {
                    x,
                    y,
                    text,
                    size,
                    bold,
                } => {
                    if !area.print_str(
                        &context.font_cache,
                        Position::new(*x as f32, *y as f32),
                        text_style(*size, *bold),
                        text,
                    )? {
                        return Err(genpdf::error::Error::new(
                            "Receipt text did not fit",
                            genpdf::error::ErrorKind::PageSizeExceeded,
                        ));
                    }
                }
                Mark::Rule { y } => {
                    let mut x = 0.0;
                    while x < WIDTH {
                        area.draw_line(
                            vec![
                                Position::new(x as f32, *y as f32),
                                Position::new((x + 1.5).min(WIDTH) as f32, *y as f32),
                            ],
                            style::Style::new(),
                        );
                        x += 2.5;
                    }
                }
            }
        }
        Ok(RenderResult {
            size: Size::new(WIDTH as f32, height),
            has_more: false,
        })
    }
}

pub(super) fn render(r: &Receipt) -> Result<Vec<u8>, ApiError> {
    let pages = plan(r)?;
    let heights: Vec<f64> = pages.iter().map(|p| p.height + PAGE_EXTRA_HEIGHT).collect();
    let mut doc = genpdf::Document::new(family()?);
    doc.set_title("HSI Sales Acknowledgment");
    doc.set_paper_size((80, CANVAS_HEIGHT as f32));
    let mut margins = genpdf::SimplePageDecorator::new();
    margins.set_margins(genpdf::Margins::vh(5, Mm::from(SIDE_MARGIN as f32)));
    doc.set_page_decorator(margins);
    for (index, page) in pages.into_iter().enumerate() {
        if index != 0 {
            doc.push(genpdf::elements::PageBreak::new());
        }
        doc.push(PageElement(page));
    }
    let mut bytes = Vec::new();
    doc.render(&mut bytes).map_err(|_| ApiError::internal())?;
    finish_pdf(&bytes, &heights)
}

// genpdf 0.2's optional image feature requires an unavailable older image
// stack. Use its existing PDF backend's lopdf version to add a lossless
// grayscale image XObject and trim each page's unused lower margin.
fn finish_pdf(bytes: &[u8], heights: &[f64]) -> Result<Vec<u8>, ApiError> {
    let fail = |_| ApiError::internal();
    let mut pdf = Pdf::load_mem(bytes).map_err(fail)?;
    let pages = pdf.get_pages();
    if pages.len() != heights.len() {
        return Err(ApiError::internal());
    }
    let mut image_dict = dictionary! {
        "Type" => "XObject", "Subtype" => "Image", "Width" => LOGO_PIXELS,
        "Height" => LOGO_PIXELS, "ColorSpace" => "DeviceGray", "BitsPerComponent" => 8,
    };
    let mut image = Stream::new(std::mem::take(&mut image_dict), LOGO.to_vec());
    image.compress().map_err(fail)?;
    let image_id = pdf.add_object(image);
    for ((number, page_id), height) in pages.into_iter().zip(heights) {
        let top = CANVAS_HEIGHT * PT_PER_MM;
        let bottom = top - height * PT_PER_MM;
        if number == 1 {
            let (direct, ids) = pdf.get_page_resources(page_id);
            let mut resources = direct
                .cloned()
                .or_else(|| {
                    ids.first()
                        .and_then(|id| pdf.get_dictionary(*id).ok().cloned())
                })
                .unwrap_or_else(Dictionary::new);
            let mut objects = resources
                .get(b"XObject")
                .ok()
                .and_then(|o| match o {
                    Object::Dictionary(d) => Some(d.clone()),
                    Object::Reference(id) => pdf.get_dictionary(*id).ok().cloned(),
                    _ => None,
                })
                .unwrap_or_else(Dictionary::new);
            objects.set("HSILogo", image_id);
            resources.set("XObject", objects);
            let resources_id = pdf.add_object(resources);
            let content = format!(
                "q {:.5} 0 0 {:.5} {:.5} {:.5} cm /HSILogo Do Q\n",
                LOGO_SIZE * PT_PER_MM,
                LOGO_SIZE * PT_PER_MM,
                (80.0 - LOGO_SIZE) / 2.0 * PT_PER_MM,
                top - (LOGO_TOP + LOGO_SIZE) * PT_PER_MM
            );
            let overlay = pdf.add_object(Stream::new(Dictionary::new(), content.into_bytes()));
            let mut contents: Vec<Object> = pdf
                .get_page_contents(page_id)
                .into_iter()
                .map(Object::Reference)
                .collect();
            contents.push(Object::Reference(overlay));
            let page = pdf
                .get_object_mut(page_id)
                .map_err(fail)?
                .as_dict_mut()
                .map_err(fail)?;
            page.set("Resources", resources_id);
            page.set("Contents", Object::Array(contents));
        }
        let page = pdf
            .get_object_mut(page_id)
            .map_err(fail)?
            .as_dict_mut()
            .map_err(fail)?;
        let bounds = Object::Array(vec![
            0.into(),
            Object::Real(bottom),
            Object::Real(80.0 * PT_PER_MM),
            Object::Real(top),
        ]);
        page.set("MediaBox", bounds.clone());
        page.set("CropBox", bounds);
    }
    let mut output = Vec::new();
    pdf.save_to(&mut output).map_err(|_| ApiError::internal())?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::business::{receipts::ReceiptItem, settings::Snapshot};
    use rust_decimal::Decimal;

    fn sample() -> Receipt {
        Receipt {
            display: Snapshot {
                business_name: "HSI Motivational Perfumes".into(),
                contact_number: None,
                contact_email: None,
                address: None,
                footer: None,
                legacy: false,
            },
            reference: "R-354BB7CCF33E40000000000000000000".into(),
            sale_reference: "S-354BB7CCF33E40000000000000000000".into(),
            status: "completed".into(),
            completed_at: "2026-12-18T07:09:00Z".parse().unwrap(),
            items: ["P SIXTY 7", "Erba Pura"]
                .into_iter()
                .map(|name| ReceiptItem {
                    name: name.into(),
                    volume_ml: 50,
                    quantity: 1,
                    unit_price: Decimal::from(320),
                    subtotal: Decimal::from(320),
                })
                .collect(),
            subtotal: Decimal::from(640),
            discount: Decimal::ZERO,
            total: Decimal::from(640),
            payment_method: "cash".into(),
            amount_received: Some(Decimal::from(700)),
            change_amount: Some(Decimal::from(60)),
            payment_reference: None,
        }
    }

    fn text(pages: &[Page]) -> String {
        pages
            .iter()
            .flat_map(|page| &page.marks)
            .filter_map(|mark| match mark {
                Mark::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn snapshot_values_and_optional_fields_are_preserved() {
        let mut receipt = sample();
        let json = serde_json::to_value(&receipt).unwrap();
        assert_eq!(json["items"][0]["unitPrice"], "320");
        assert_eq!(json["total"], "640");
        let normal = text(&plan(&receipt).unwrap());
        for value in [
            "HSI Motivational Perfumes",
            "SALES ACKNOWLEDGMENT",
            "3:09 PM",
            "Dec 18, 2026",
            "₱320.00",
            "₱640.00",
            "₱0.00",
            "₱700.00",
            "₱60.00",
            "Cash",
            "Thank you for your purchase!",
        ] {
            assert!(normal.contains(value), "{value}");
        }
        receipt.status = "voided".into();
        receipt.display.legacy = true;
        receipt.display.footer = Some("Custom footer".into());
        receipt.display.address = Some("Manila".into());
        receipt.payment_method = "gcash".into();
        receipt.amount_received = None;
        receipt.change_amount = None;
        receipt.payment_reference = Some("PAY-123".into());
        receipt.discount = Decimal::from(10);
        receipt.total = Decimal::from(630);
        let text = text(&plan(&receipt).unwrap());
        for value in [
            "VOIDED",
            "Custom footer",
            "Manila",
            "GCash",
            "PAY-123",
            "₱630.00",
            "₱10.00",
        ] {
            assert!(text.contains(value), "{value}");
        }
        assert!(!text.contains("Received"));
        assert!(!text.contains("Change"));
        receipt.payment_method = "bank".into();
        assert!(self::text(&plan(&receipt).unwrap()).contains("Bank transfer"));
    }

    #[test]
    fn editorial_rows_fit_and_long_values_remain_complete() {
        let mut receipt = sample();
        receipt.reference = "R-354BB7CCF33E4EE5904C6CFE5BF6020C".into();
        receipt.sale_reference = "S-354BB7CCF33E4EE5904C6CFE5BF6020C".into();
        let pages = plan(&receipt).unwrap();
        let marks = &pages[0].marks;
        let position = |value: &str| {
            marks
                .iter()
                .find_map(|mark| match mark {
                    Mark::Text { x, y, text, .. } if text == value => Some((*x, *y)),
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(position("Receipt").1, position(&receipt.reference).1);
        assert_eq!(position("Sale").1, position(&receipt.sale_reference).1);
        assert!(position(&receipt.reference).0 > position("Receipt").0);
        assert!(position(" · 50 mL").0 > position(&receipt.items[0].name).0);
        assert!(text(&pages).contains("Scent Purchases"));

        receipt.reference = format!("R-{}", "ABC123".repeat(40));
        let pages = plan(&receipt).unwrap();
        let layout = Layout::new().unwrap();
        assert_eq!(
            layout
                .wrap(&receipt.reference, text_style(8, false))
                .concat(),
            receipt.reference
        );
        for page in pages {
            for mark in page.marks {
                if let Mark::Text {
                    x,
                    text,
                    size,
                    bold,
                    ..
                } = mark
                {
                    assert!(x + layout.width(&text, text_style(size, bold)) <= WIDTH + 0.01);
                }
            }
        }
    }

    #[test]
    fn wraps_long_values_and_paginates_without_overflow() {
        let mut receipt = sample();
        receipt.reference = format!("R-{}", "ABC123".repeat(30));
        receipt.sale_reference = format!("S-{}", "XYZ456".repeat(30));
        receipt.display.business_name = "Long business name ".repeat(12);
        receipt.display.footer = Some("A long footer ".repeat(35));
        receipt.payment_reference = Some("P".repeat(200));
        receipt.items[0].name = "Long perfume name ".repeat(25);
        receipt.items[0].quantity = 12;
        receipt.items[0].subtotal = Decimal::from(3840);
        for _ in 0..80 {
            receipt.items.push(ReceiptItem {
                name: "Perfume".into(),
                volume_ml: 50,
                quantity: 2,
                unit_price: Decimal::from(123456),
                subtotal: Decimal::from(246912),
            });
        }
        let pages = plan(&receipt).unwrap();
        assert!(pages.len() > 2);
        let layout = Layout::new().unwrap();
        for page in &pages {
            assert!(page.height <= MAX_CONTENT);
            for mark in &page.marks {
                if let Mark::Text {
                    x,
                    y,
                    text,
                    size,
                    bold,
                } = mark
                {
                    assert!(*x >= 0.0 && *y < page.height);
                    assert!(*x + layout.width(text, text_style(*size, *bold)) <= WIDTH + 0.01);
                }
            }
        }
        let wrapped = layout
            .wrap(&receipt.reference, text_style(10, false))
            .concat();
        assert_eq!(wrapped, receipt.reference);
        assert!(text(&pages).contains("12 × ₱320.00"));
        assert_eq!(
            Pdf::load_mem(&render(&receipt).unwrap())
                .unwrap()
                .get_pages()
                .len(),
            pages.len()
        );
    }

    #[test]
    fn pdf_has_thermal_dimensions_logo_and_embedded_fonts() {
        let receipt = sample();
        let bytes = render(&receipt).unwrap();
        let pdf = Pdf::load_mem(&bytes).unwrap();
        let pages = pdf.get_pages();
        assert_eq!(pages.len(), 1);
        let page = *pages.values().next().unwrap();
        let bounds = pdf
            .get_dictionary(page)
            .unwrap()
            .get(b"MediaBox")
            .unwrap()
            .as_array()
            .unwrap();
        let bottom = bounds[1].as_f64().unwrap();
        let right = bounds[2].as_f64().unwrap();
        let top = bounds[3].as_f64().unwrap();
        assert!((right / PT_PER_MM - 80.0).abs() < 0.01);
        assert!((top - bottom) / PT_PER_MM < 180.0);
        let resources = pdf.get_page_resources(page).1;
        let resources = pdf.get_dictionary(resources[0]).unwrap();
        let logo = resources
            .get(b"XObject")
            .unwrap()
            .as_dict()
            .unwrap()
            .get(b"HSILogo")
            .unwrap()
            .as_reference()
            .unwrap();
        let logo = pdf.get_object(logo).unwrap().as_stream().unwrap();
        assert_eq!(
            logo.dict.get(b"Subtype").unwrap().as_name().unwrap(),
            b"Image"
        );
        // lopdf deliberately refuses to decompress image streams directly.
        let mut compressed_logo = logo.clone();
        compressed_logo.dict.remove(b"Subtype");
        assert_eq!(compressed_logo.decompressed_content().unwrap(), LOGO);
        let fonts = resources.get(b"Font").unwrap();
        let fonts = match fonts {
            Object::Reference(id) => pdf.get_dictionary(*id).unwrap(),
            Object::Dictionary(dict) => dict,
            _ => panic!("Invalid font resources"),
        };
        assert!(!fonts.is_empty());
        if let Some(dir) = std::env::var_os("HSI_RECEIPT_TEST_PDF_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("short.pdf"), bytes).unwrap();
            let mut long = sample();
            for i in 0..60 {
                long.items.push(ReceiptItem {
                    name: format!("Long perfume name number {i} with special edition"),
                    volume_ml: 100,
                    quantity: 2,
                    unit_price: Decimal::from(320),
                    subtotal: Decimal::from(640),
                });
            }
            std::fs::write(dir.join("long.pdf"), render(&long).unwrap()).unwrap();
        }
    }

    #[test]
    fn png_uses_full_planned_pages_and_bounded_parts() {
        let mut receipt = sample();
        let (short, count) = render_png(&receipt, 1).unwrap();
        assert_eq!(count, 1);
        let image = image::load_from_memory(&short).unwrap().to_luma8();
        assert_eq!(image.width(), 945);
        let expected_height =
            ((plan(&receipt).unwrap()[0].height + PAGE_EXTRA_HEIGHT) * 300.0 / 25.4).round() as u32;
        assert!((i64::from(image.height()) - i64::from(expected_height)).abs() <= 1);
        assert_eq!(image.get_pixel(0, 0).0[0], 255);
        assert!((60..320).any(|y| (340..600).any(|x| image.get_pixel(x, y).0[0] < 100)));
        assert!(render_png(&receipt, 0).is_err());
        assert!(render_png(&receipt, 2).is_err());
        for _ in 0..100 {
            receipt.items.push(ReceiptItem {
                name: "Long perfume name with special edition".into(),
                volume_ml: 100,
                quantity: 3,
                unit_price: Decimal::from(320),
                subtotal: Decimal::from(960),
            });
        }
        let (last, parts) = render_png(&receipt, 1).unwrap();
        assert!(parts > 1);
        let first = image::load_from_memory(&last).unwrap().to_luma8();
        assert!(first.height() <= 11300);
        let (last, _) = render_png(&receipt, parts).unwrap();
        assert!(image::load_from_memory(&last).unwrap().height() > 0);
        assert!(render_png(&receipt, parts + 1).is_err());
        if let Some(dir) = std::env::var_os("HSI_RECEIPT_TEST_PDF_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("short.png"), short).unwrap();
            std::fs::write(
                dir.join("long-part-1.png"),
                render_png(&receipt, 1).unwrap().0,
            )
            .unwrap();
        }
    }
}
