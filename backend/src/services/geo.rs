use crate::models::OfficeLocationDto;

const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

/// Calculate great-circle distance in meters between two WGS84 coordinates using Haversine formula.
pub fn haversine_distance_meters(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();

    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();

    let a = (d_lat / 2.0).sin().powi(2)
        + lat1_rad.cos() * lat2_rad.cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    (EARTH_RADIUS_METERS * c * 100.0).round() / 100.0
}

/// Find the nearest office location and compute its distance in meters.
pub fn find_nearest_office(
    lat: f64,
    lng: f64,
    offices: &[OfficeLocationDto],
) -> Option<(OfficeLocationDto, f64)> {
    offices
        .iter()
        .map(|office| {
            let dist = haversine_distance_meters(lat, lng, office.latitude, office.longitude);
            (office.clone(), dist)
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn test_haversine_same_point_is_zero() {
        let dist = haversine_distance_meters(-6.225014, 106.809570, -6.225014, 106.809570);
        assert_eq!(dist, 0.0);
    }

    #[test]
    fn test_haversine_nearby_point_within_100m() {
        // Roughly ~55m north of SCBD Jakarta
        let dist = haversine_distance_meters(-6.225014, 106.809570, -6.224514, 106.809570);
        assert!(dist > 50.0 && dist < 60.0, "expected ~55m, got {dist}");
    }

    #[test]
    fn test_find_nearest_office() {
        let jakarta = OfficeLocationDto {
            id: Uuid::new_v4().to_string(),
            name: "Jakarta".into(),
            address: "SCBD".into(),
            latitude: -6.225014,
            longitude: 106.809570,
            radius_meters: 150.0,
            is_active: true,
        };
        let bandung = OfficeLocationDto {
            id: Uuid::new_v4().to_string(),
            name: "Bandung".into(),
            address: "Dago".into(),
            latitude: -6.891480,
            longitude: 107.610659,
            radius_meters: 150.0,
            is_active: true,
        };

        let (nearest, dist) =
            find_nearest_office(-6.891500, 107.610700, &[jakarta, bandung]).unwrap();
        assert_eq!(nearest.name, "Bandung");
        assert!(dist < 20.0);
    }
}
