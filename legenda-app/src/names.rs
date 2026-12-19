//! Надписи окна латиницей: встроенный шрифт Bevy не знает кириллицы, а свой
//! шрифт это ассет со своей лицензией. Предметы идут по таблице, реплики,
//! имена и цели транслитом.
use bevy::prelude::*;

/// Подпись и цвет значка предмета по его `id`; незнакомый предмет серый.
pub fn item(id: &str) -> (String, Color) {
    let (label, color) = match id {
        "гриб" => ("MUSHROOM", Color::srgb(0.85, 0.25, 0.2)),
        "яблоко" => ("APPLE", Color::srgb(0.4, 0.85, 0.3)),
        "латунь" => ("GEAR", Color::srgb(0.85, 0.7, 0.3)),
        "ключ" => ("KEY", Color::srgb(0.95, 0.9, 0.6)),
        other => return (translit(other).to_uppercase(), Color::srgb(0.7, 0.7, 0.7)),
    };
    (label.to_string(), color)
}

/// Транслит по таблице контракта: `ж` это `zh`, `щ` `shch`, `ь` и `ъ`
/// пропадают; заглавная буква остаётся заглавной, кавычки-ёлочки прямые.
pub fn translit(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let latin = match lower {
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "g",
            'д' => "d",
            'е' | 'э' => "e",
            'ё' => "yo",
            'ж' => "zh",
            'з' => "z",
            'и' => "i",
            'й' | 'ы' => "y",
            'к' => "k",
            'л' => "l",
            'м' => "m",
            'н' => "n",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'у' => "u",
            'ф' => "f",
            'х' => "kh",
            'ц' => "ts",
            'ч' => "ch",
            'ш' => "sh",
            'щ' => "shch",
            'ь' | 'ъ' => "",
            'ю' => "yu",
            'я' => "ya",
            '«' | '»' => "\"",
            _ => {
                out.push(ch);
                continue;
            }
        };
        if ch != lower {
            let mut letters = latin.chars();
            out.extend(letters.next().map(|first| first.to_ascii_uppercase()));
            out.extend(letters);
        } else {
            out.push_str(latin);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::translit;

    #[test]
    fn translit_follows_the_contract_table() {
        assert_eq!(translit("Часовщик"), "Chasovshchik");
        assert_eq!(
            translit("Встали в четверть четвёртого."),
            "Vstali v chetvert chetvyortogo."
        );
        assert_eq!(
            translit("Ключ от часов пропал."),
            "Klyuch ot chasov propal."
        );
        assert_eq!(translit("«Подъезд» и щи"), "\"Podezd\" i shchi");
    }
}
