#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_reservation() {
        let res = FeatureReservation::new(
            "project1",
            "user-entity",
            "dev1",
            ReservationType::Exclusive,
            60,
            "Adding user entity",
        );

        assert_eq!(res.project_id, "project1");
        assert_eq!(res.feature_name, "user-entity");
        assert_eq!(res.reserved_by, "dev1");
        assert!(res.is_valid());
    }

    #[test]
    fn test_exclusive_reservation() {
        let res = FeatureReservation::new(
            "project1",
            "user-entity",
            "dev1",
            ReservationType::Exclusive,
            60,
            "Adding user entity",
        );

        assert!(res.can_modify("dev1"));
        assert!(!res.can_modify("dev2"));
    }

    #[test]
    fn test_shared_reservation() {
        let mut res = FeatureReservation::new(
            "project1",
            "user-entity",
            "dev1",
            ReservationType::Shared,
            60,
            "Adding user entity",
        );

        assert!(res.can_modify("dev1"));
        assert!(!res.can_modify("dev2"));

        res.add_collaborator("dev2".to_string()).unwrap();
        assert!(res.can_modify("dev2"));
    }

    #[test]
    fn test_optimistic_reservation() {
        let res = FeatureReservation::new(
            "project1",
            "user-entity",
            "dev1",
            ReservationType::Optimistic,
            60,
            "Adding user entity",
        );

        assert!(res.can_modify("dev1"));
        assert!(res.can_modify("dev2"));
        assert!(res.can_modify("dev3"));
    }

    #[test]
    fn test_release_reservation() {
        let mut res = FeatureReservation::new(
            "project1",
            "user-entity",
            "dev1",
            ReservationType::Exclusive,
            60,
            "Adding user entity",
        );

        res.release("Completed");
        assert!(!res.is_valid());
        assert_eq!(res.release_reason, Some("Completed".to_string()));
    }

    #[test]
    fn test_extend_reservation() {
        let mut res = FeatureReservation::new(
            "project1",
            "user-entity",
            "dev1",
            ReservationType::Exclusive,
            60,
            "Adding user entity",
        );

        let original_expiry = res.expires_at;
        res.extend(30).unwrap();
        assert!(res.expires_at > original_expiry);
    }

    #[test]
    fn test_reservation_manager() {
        let mut manager = FeatureReservationManager::new(60, 480);

        let res_id = manager
            .reserve_feature(
                "project1",
                "user-entity",
                "dev1",
                ReservationType::Exclusive,
                "Adding user entity",
            )
            .unwrap();

        assert!(manager.can_modify("project1", "user-entity", "dev1"));
        assert!(!manager.can_modify("project1", "user-entity", "dev2"));

        manager.release_reservation(&res_id, "Completed").unwrap();
        assert!(manager.can_modify("project1", "user-entity", "dev2"));
    }

    #[test]
    fn test_exclusive_conflict() {
        let mut manager = FeatureReservationManager::new(60, 480);

        manager
            .reserve_feature(
                "project1",
                "user-entity",
                "dev1",
                ReservationType::Exclusive,
                "Adding user entity",
            )
            .unwrap();

        let result = manager.reserve_feature(
            "project1",
            "user-entity",
            "dev2",
            ReservationType::Exclusive,
            "Also adding user entity",
        );

        assert!(result.is_err());
    }

    #[test]
    #[ignore]
    fn test_list_reservations() {
        let mut manager = FeatureReservationManager::new(60, 480);

        manager
            .reserve_feature(
                "project1",
                "user-entity",
                "dev1",
                ReservationType::Exclusive,
                "Adding user entity",
            )
            .unwrap();

        manager
            .reserve_feature(
                "project1",
                "order-entity",
                "dev2",
                ReservationType::Exclusive,
                "Adding order entity",
            )
            .unwrap();

        let reservations = manager.list_active_reservations("project1");
        assert_eq!(reservations.len(), 2);

        let dev1_reservations = manager.list_developer_reservations("dev1");
        assert_eq!(dev1_reservations.len(), 1);
    }
}

