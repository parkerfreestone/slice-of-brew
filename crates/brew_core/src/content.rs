use std::{collections::BTreeMap, fmt};

use serde::Deserialize;

#[derive(Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BrewingStep {
    pub minutes: u32,
    pub energy: u8,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Brewing {
    pub fermentation_minutes: u64,
    pub mash: BrewingStep,
    pub boil: BrewingStep,
    pub pitch: BrewingStep,
    pub keg: BrewingStep,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Beer {
    pub name: String,
    pub price_cents: u32,
    pub servings_per_batch: u32,
}
#[derive(Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sleep {
    pub minutes_per_energy: u32,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Content {
    pub brewing: Brewing,
    pub sleep: Sleep,

    #[serde(default)]
    pub beers: BTreeMap<String, Beer>,
}

#[derive(Debug, PartialEq)]
pub enum ContentError {
    Toml(toml::de::Error),
    NoBeers,
    ZeroMinutesPerEnergy,
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            Self::Toml(e) => write!(f, "TOML Error, {}", e),
            Self::NoBeers => write!(f, "no beers defined: add at least one [beers.<id>] table"),
            Self::ZeroMinutesPerEnergy => write!(f, "minutes_per_energy must be at least 1"),
        }
    }
}

impl Content {
    pub fn from_toml(text: &str) -> Result<Content, ContentError> {
        let result = toml::from_str::<Content>(text);

        match result {
            Ok(content) => {
                if content.beers.is_empty() {
                    return Err(ContentError::NoBeers);
                };

                if content.sleep.minutes_per_energy == 0 {
                    return Err(ContentError::ZeroMinutesPerEnergy);
                };

                Ok(content)
            }
            Err(e) => Err(ContentError::Toml(e)),
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    const BASE_CONTENT: &str = r#"
[brewing]
fermentation_minutes = 2880

[brewing.mash]
minutes = 60
energy = 15

[brewing.boil]
minutes = 90
energy = 15

[brewing.pitch]
minutes = 15
energy = 5

[brewing.keg]
minutes = 30
energy = 10

[sleep]
minutes_per_energy = 5

[beers.pale_ale]
name = "Pale Ale"
price_cents = 500
servings_per_batch = 40
    "#;

    #[test]
    fn base_content_parses() {
        let base_content = include_str!("../../../godot/content/base/brewing.toml");
        let content_toml = Content::from_toml(base_content).expect("base file should parse");

        assert_eq!(content_toml.brewing.fermentation_minutes, 2880);
        assert_eq!(
            content_toml.brewing.mash,
            BrewingStep {
                minutes: 60,
                energy: 15
            }
        );
        assert_eq!(
            content_toml.sleep,
            Sleep {
                minutes_per_energy: 5
            }
        );
        assert_eq!(
            content_toml.beers["pale_ale"],
            Beer {
                name: String::from("Pale Ale"),
                price_cents: 500,
                servings_per_batch: 40
            }
        );
    }

    #[test]
    fn from_toml_returns_err_given_garbled_text() {
        let result = Content::from_toml("THIS, IS[] n0t %toml");
        assert!(matches!(result, Err(ContentError::Toml(_))))
    }

    #[test]
    fn from_toml_returns_err_when_missing_step() {
        let result = Content::from_toml(
            &BASE_CONTENT.replace("[brewing.boil]\nminutes = 90\nenergy = 15", ""),
        );
        assert!(matches!(result, Err(ContentError::Toml(_))));
    }

    #[test]
    fn from_toml_unknown_field_is_an_error() {
        let content = format!("{BASE_CONTENT} {}", "\ncolor = \"gold\"");
        let result = Content::from_toml(&content);
        assert_ne!(content, BASE_CONTENT);

        assert!(matches!(result, Err(ContentError::Toml(_))));
    }

    #[test]
    fn from_toml_returns_err_on_negative_price() {
        let result =
            Content::from_toml(&BASE_CONTENT.replace("price_cents = 500", "price_cents = -500"));
        assert!(matches!(result, Err(ContentError::Toml(_))));
    }

    #[test]
    fn from_toml_returns_err_with_no_beers_supplied() {
        let result = Content::from_toml(&BASE_CONTENT.replace(
            "[beers.pale_ale]\nname = \"Pale Ale\"\nprice_cents = 500\nservings_per_batch = 40",
            "",
        ));
        assert!(matches!(result, Err(ContentError::NoBeers)));
    }

    #[test]
    fn from_toml_returns_err_with_zero_sleep_rate() {
        let result = Content::from_toml(
            &BASE_CONTENT.replace("minutes_per_energy = 5", "minutes_per_energy = 0"),
        );
        assert!(matches!(result, Err(ContentError::ZeroMinutesPerEnergy)));
    }
}
