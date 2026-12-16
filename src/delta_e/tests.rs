use super::*;
use crate::lab::Lab;
use crate::oklab::OKLab;
use crate::srgb::Srgb;

/// The 34 CIEDE2000 test pairs published by Sharma, Wu and Dalal (2005), "The
/// CIEDE2000 color-difference formula: implementation notes, supplementary test
/// data, and mathematical observations", Color Research & Application 30(1):21-30.
///
/// Source data: `ciede2000testdata.txt` from Gaurav Sharma's page at the University
/// of Rochester. Columns: L1, a1, b1, L2, a2, b2, dE00. The published dE00 is rounded
/// to four decimals, which is the tolerance used below.
const SHARMA: [[f64; 7]; 34] = [
    [50.0, 2.6772, -79.7751, 50.0, 0.0, -82.7485, 2.0425],
    [50.0, 3.1571, -77.2803, 50.0, 0.0, -82.7485, 2.8615],
    [50.0, 2.8361, -74.0200, 50.0, 0.0, -82.7485, 3.4412],
    [50.0, -1.3802, -84.2814, 50.0, 0.0, -82.7485, 1.0000],
    [50.0, -1.1848, -84.8006, 50.0, 0.0, -82.7485, 1.0000],
    [50.0, -0.9009, -85.5211, 50.0, 0.0, -82.7485, 1.0000],
    [50.0, 0.0000, 0.0000, 50.0, -1.0000, 2.0000, 2.3669],
    [50.0, -1.0000, 2.0000, 50.0, 0.0000, 0.0000, 2.3669],
    [50.0, 2.4900, -0.0010, 50.0, -2.4900, 0.0009, 7.1792],
    [50.0, 2.4900, -0.0010, 50.0, -2.4900, 0.0010, 7.1792],
    [50.0, 2.4900, -0.0010, 50.0, -2.4900, 0.0011, 7.2195],
    [50.0, 2.4900, -0.0010, 50.0, -2.4900, 0.0012, 7.2195],
    [50.0, -0.0010, 2.4900, 50.0, 0.0009, -2.4900, 4.8045],
    [50.0, -0.0010, 2.4900, 50.0, 0.0010, -2.4900, 4.8045],
    [50.0, -0.0010, 2.4900, 50.0, 0.0011, -2.4900, 4.7461],
    [50.0, 2.5000, 0.0000, 50.0, 0.0000, -2.5000, 4.3065],
    [50.0, 2.5000, 0.0000, 73.0, 25.0, -18.0, 27.1492],
    [50.0, 2.5000, 0.0000, 61.0, -5.0, 29.0, 22.8977],
    [50.0, 2.5000, 0.0000, 56.0, -27.0, -3.0, 31.9030],
    [50.0, 2.5000, 0.0000, 58.0, 24.0, 15.0, 19.4535],
    [50.0, 2.5000, 0.0000, 50.0, 3.1736, 0.5854, 1.0000],
    [50.0, 2.5000, 0.0000, 50.0, 3.2972, 0.0000, 1.0000],
    [50.0, 2.5000, 0.0000, 50.0, 1.8634, 0.5757, 1.0000],
    [50.0, 2.5000, 0.0000, 50.0, 3.2592, 0.3350, 1.0000],
    [
        60.2574, -34.0099, 36.2677, 60.4626, -34.1751, 39.4387, 1.2644,
    ],
    [
        63.0109, -31.0961, -5.8663, 62.8187, -29.7946, -4.0864, 1.2630,
    ],
    [61.2901, 3.7196, -5.3901, 61.4292, 2.2480, -4.9620, 1.8731],
    [35.0831, -44.1164, 3.7933, 35.0232, -40.0716, 1.5901, 1.8645],
    [
        22.7233, 20.0904, -46.6940, 23.0331, 14.9730, -42.5619, 2.0373,
    ],
    [36.4612, 47.8580, 18.3852, 36.2715, 50.5065, 21.2231, 1.4146],
    [90.8027, -2.0831, 1.4410, 91.1528, -1.6435, 0.0447, 1.4441],
    [90.9257, -0.5406, -0.9208, 88.6381, -0.8985, -0.7239, 1.5381],
    [6.7747, -0.2908, -2.4247, 5.8714, -0.0985, -2.2286, 0.6377],
    [2.0776, 0.0795, -1.1350, 0.9033, -0.0636, -0.5514, 0.9082],
];

fn pair(row: [f64; 7]) -> (Lab, Lab, f64) {
    let one = Lab {
        l: row[0],
        a: row[1],
        b: row[2],
    };
    let two = Lab {
        l: row[3],
        a: row[4],
        b: row[5],
    };
    (one, two, row[6])
}

#[test]
fn ciede2000_matches_all_sharma_pairs() {
    for row in SHARMA {
        let (one, two, expected) = pair(row);
        let got = delta_e_2000(one, two);
        assert!(
            (got - expected).abs() < 1e-4,
            "{one:?} vs {two:?}: got {got}, published {expected}"
        );
        // CIEDE2000 is symmetric.
        let reverse = delta_e_2000(two, one);
        assert!((reverse - got).abs() < 1e-12, "{reverse} vs {got}");
    }
}

#[test]
fn ciede2000_is_zero_for_identical_colours() {
    let lab = Lab {
        l: 54.29,
        a: 80.81,
        b: 69.88,
    };
    assert_eq!(delta_e_2000(lab, lab), 0.0);
}

#[test]
fn oklab_distance_is_euclidean() {
    let black = OKLab {
        l: 0.0,
        a: 0.0,
        b: 0.0,
    };
    let white = OKLab {
        l: 1.0,
        a: 0.0,
        b: 0.0,
    };
    assert!((delta_e_ok(black, white) - 1.0).abs() < 1e-12);
    assert_eq!(delta_e_ok(white, white), 0.0);
    let sample = OKLab {
        l: 0.3,
        a: -0.4,
        b: 0.0,
    };
    assert!((delta_e_ok(black, sample) - 0.5).abs() < 1e-12);
}

#[test]
fn oklab_distance_between_srgb_red_and_green() {
    let red = OKLab::from(Srgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    });
    let green = OKLab::from(Srgb {
        r: 0.0,
        g: 1.0,
        b: 0.0,
    });
    let got = delta_e_ok(red, green);
    assert!((got - 0.5198128892674524).abs() < 1e-9, "{got}");
}
