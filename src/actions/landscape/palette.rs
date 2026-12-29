use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Amber,
    Alpine,
    Rose,
    Forest,
    Indigo,
}

pub struct Palette {
    pub sky: [&'static str; 3],
    pub sun: &'static str,
    pub ridges: [&'static str; 5],
    pub lake: [&'static str; 3],
}

impl Theme {
    pub fn palette(self) -> Palette {
        match self {
            Self::Amber => Palette {
                sky: ["#bc4753", "#ff9160", "#ffdd8f"],
                sun: "#fff5c1",
                ridges: ["#e48455", "#b75145", "#733745", "#38273b", "#181b2b"],
                lake: ["#f7905c", "#cb5852", "#4a2942"],
            },
            Self::Alpine => Palette {
                sky: ["#26659d", "#6eb7db", "#fff5cf"],
                sun: "#fffae2",
                ridges: ["#93bec6", "#4e93ab", "#1c657c", "#124154", "#082337"],
                lake: ["#95d2d4", "#3a9cba", "#125373"],
            },
            Self::Rose => Palette {
                sky: ["#806abb", "#efa3b2", "#ffd6a5"],
                sun: "#fff1de",
                ridges: ["#cd8589", "#a05c85", "#693e76", "#462e60", "#251d40"],
                lake: ["#ffbe9f", "#dc808f", "#643671"],
            },
            Self::Forest => Palette {
                sky: ["#47898d", "#a8c6a0", "#ffe0a3"],
                sun: "#fff2b9",
                ridges: ["#b7b17a", "#678d69", "#397064", "#1c4b4a", "#0a2b32"],
                lake: ["#cfce95", "#589981", "#164951"],
            },
            Self::Indigo => Palette {
                sky: ["#101638", "#33478a", "#df9ab2"],
                sun: "#e3eeff",
                ridges: ["#8c7fa9", "#555697", "#353b78", "#1f2556", "#0c122f"],
                lake: ["#797abc", "#39528e", "#14193d"],
            },
        }
    }
}
