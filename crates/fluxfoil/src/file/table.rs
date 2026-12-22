//! Peak areas in a table: text with separators, or an Excel workbook.

use std::io::Cursor;

use calamine::{Data, Reader, Xlsx};

use super::{Area, Content, CountFile, Format};
use crate::error::{Error, Result};

type Rows = Vec<Vec<String>>;

pub fn text(text: &str) -> Result<CountFile> {
    read(&text.lines().map(cells).collect(), Format::Table)
}

/// Reads the first sheet that has a table of peaks.
pub fn workbook(bytes: &[u8]) -> Result<CountFile> {
    let broken = |e: calamine::XlsxError| Error::new(format!("not an Excel workbook: {e}"));
    let mut workbook = Xlsx::new(Cursor::new(bytes)).map_err(broken)?;
    let mut first_error = None;
    for name in workbook.sheet_names() {
        let sheet = workbook.worksheet_range(&name).map_err(broken)?;
        let rows = sheet
            .rows()
            .map(|row| row.iter().map(cell).collect())
            .collect();
        match read(&rows, Format::Workbook) {
            Ok(file) => return Ok(file),
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    Err(first_error.unwrap_or_else(|| Error::new("the workbook is empty")))
}

fn cell(data: &Data) -> String {
    match data {
        Data::Empty | Data::Error(_) => String::new(),
        other => other.to_string(),
    }
}

/// Tabs separate before semicolons, and those before spaces or commas, because
/// a comma can also be the decimal mark.
fn cells(line: &str) -> Vec<String> {
    let split = |mark: char| {
        line.split(mark)
            .map(|cell| cell.trim().trim_matches('"').trim().to_owned())
            .collect()
    };
    let words: Vec<&str> = line.split_whitespace().collect();
    let spaced = words.len() > 1 && words.iter().all(|word| digits(word));
    if line.contains('\t') {
        split('\t')
    } else if line.contains(';') {
        split(';')
    } else if spaced {
        words.into_iter().map(str::to_owned).collect()
    } else {
        split(',')
    }
}

fn digits(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit() || c == '-')
        && word.ends_with(|c: char| c.is_ascii_digit())
}

#[derive(Clone, Copy)]
struct Columns {
    energy: usize,
    net: usize,
    sigma: usize,
    /// The uncertainty is a share of the area.
    percent: bool,
}

fn read(rows: &Rows, format: Format) -> Result<CountFile> {
    let comma = Comma::of(rows)?;
    let heading = rows.iter().position(|row| Columns::named(row).is_some());
    let (columns, start) = match heading {
        Some(at) => (Columns::named(&rows[at]).expect("just found"), at + 1),
        None => (Columns::FIRST_THREE, 0),
    };
    let mut areas = Vec::new();
    for (index, row) in rows.iter().enumerate().skip(start) {
        let number = |column: usize| row.get(column).and_then(|cell| comma.number(cell));
        let (Some(energy_kev), Some(net)) = (number(columns.energy), number(columns.net)) else {
            continue;
        };
        let place = |e: Error| e.within(format_args!("row {}", index + 1));
        let sigma = number(columns.sigma)
            .filter(|sigma| *sigma >= 0.0)
            .ok_or_else(|| place(Error::new("the area has no uncertainty")))?;
        areas.push(Area {
            energy_kev,
            net,
            net_sigma: if columns.percent {
                sigma / 100.0 * net.abs()
            } else {
                sigma
            },
        });
    }
    if areas.is_empty() {
        return Err(Error::new(
            "not a spectrum, and no table with an energy, a net area and its uncertainty",
        ));
    }
    let time = |names: [&str; 2]| {
        rows.iter().find_map(|row| {
            let title = row.first()?.to_lowercase();
            let named = names.iter().any(|name| title.contains(name));
            named.then(|| row[1..].iter().find_map(|cell| comma.number(cell)))?
        })
    };
    Ok(CountFile {
        format,
        started: None,
        live: time(["live", "vivo"]),
        real: time(["real time", "tiempo real"]),
        scale: None,
        content: Content::Areas(areas),
    })
}

impl Columns {
    const FIRST_THREE: Self = Self {
        energy: 0,
        net: 1,
        sigma: 2,
        percent: false,
    };

    /// The columns by their titles, in English or Spanish.
    fn named(row: &[String]) -> Option<Self> {
        let titles: Vec<String> = row.iter().map(|cell| cell.to_lowercase()).collect();
        let find = |words: &[&str], taken: &[usize]| {
            (0..titles.len())
                .find(|i| !taken.contains(i) && words.iter().any(|word| titles[*i].contains(word)))
        };
        let energy = find(&["energ", "kev"], &[])?;
        let sigma = find(&["unc", "incert", "error", "sigma", "σ", "±"], &[energy])?;
        let net = find(
            &["net", "area", "área", "count", "cuentas"],
            &[energy, sigma],
        )?;
        Some(Self {
            energy,
            net,
            sigma,
            percent: titles[sigma].contains('%'),
        })
    }
}

/// What a comma inside a number means in a file.
#[derive(Clone, Copy, PartialEq)]
enum Comma {
    Decimal,
    Thousands,
}

impl Comma {
    /// `12,345` alone has two readings, so the other numbers decide.
    fn of(rows: &Rows) -> Result<Self> {
        let numbers = || rows.iter().flatten().filter(|cell| digits(cell));
        let grouped = |cell: &str| {
            let mut parts = cell.trim_start_matches('-').split(',');
            let first = parts.next().unwrap_or_default();
            (1..=3).contains(&first.len())
                && first != "0"
                && parts.all(|part| part.split('.').next().unwrap_or_default().len() == 3)
        };
        let commas = || numbers().filter(|cell| cell.contains(','));
        if commas().next().is_none() || commas().any(|cell| !grouped(cell)) {
            return Ok(Self::Decimal);
        }
        if numbers().any(|cell| cell.contains('.')) {
            return Ok(Self::Thousands);
        }
        Err(Error::new(format!(
            "`{}` can be read in two ways; write the numbers without a mark for thousands",
            commas().next().expect("one was found")
        )))
    }

    fn number(self, cell: &str) -> Option<f64> {
        let cell = cell.trim_start_matches('±').trim_end_matches('%').trim();
        let plain = match self {
            Self::Thousands => cell.replace(',', ""),
            Self::Decimal if cell.contains(',') => cell.replace('.', "").replace(',', "."),
            Self::Decimal => cell.to_owned(),
        };
        plain.parse().ok().filter(|number: &f64| number.is_finite())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn areas(table: &str) -> Vec<[f64; 3]> {
        let Content::Areas(areas) = text(table).unwrap().content else {
            panic!("a table holds areas");
        };
        areas
            .iter()
            .map(|a| [a.energy_kev, a.net, a.net_sigma])
            .collect()
    }

    #[test]
    fn tables_differ_in_separators_decimal_marks_and_columns() {
        let gold = vec![[411.8, 12345.5, 120.0]];
        assert_eq!(areas("411.8, 12345.5, 120\n"), gold);
        assert_eq!(areas("411,8 12345,5 120"), gold);
        assert_eq!(
            areas("Energía (keV);Área neta;Incertidumbre\n411,8;12.345,5;120"),
            gold
        );
        assert_eq!(
            areas("ROI\tNet area uncert.\tNet area\tEnergy\n1\t120\t12,345.5\t411.8"),
            gold
        );
        assert_eq!(
            areas("keV,net,error %\n100,2000,1.5"),
            [[100.0, 2000.0, 30.0]]
        );
    }

    #[test]
    fn a_table_can_bring_its_counting_times() {
        let file = text("Live time (s),100\nReal time (s),105\nkeV,area,sigma\n411.8,900,30");
        let file = file.unwrap();
        assert_eq!([file.live, file.real], [Some(100.0), Some(105.0)]);
    }

    #[test]
    fn a_number_of_two_readings_is_refused() {
        assert!(text("411\t12,345\t120").is_err());
        assert!(text("411.8\t12345").is_err());
    }
}
