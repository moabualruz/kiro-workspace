//! Feature reservation system for multi-user collaboration
//!
//! Provides mechanisms for developers to reserve features and specs to prevent
//! concurrent modifications and coordinate work.

use crate::metadata::error::{MetadataError, MetadataResult};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type of feature reservation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReservationType {
    /// Only one developer can modify
    Exclusive,

    /// Multiple developers can coordinate
    Shared,

    /// No explicit reservation (optimistic)
    Optimistic,
}

impl std::fmt::Display for ReservationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReservationType::Exclusive => write!(f, "Exclusive"),
            ReservationType::Shared => write!(f, "Shared"),
            ReservationType::Optimistic => write!(f, "Optimistic"),
        }
    }
}

/// Feature reservation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureReservation {
    /// Unique reservation ID
    pub reservation_id: String,

    /// Project ID
    pub project_id: String,

    /// Feature or spec name
    pub feature_name: String,

    /// Developer who reserved it
    pub reserved_by: String,

    /// Type of reservation
    pub reservation_type: ReservationType,

    /// When the reservation was created
    pub reserved_at: DateTime<Utc>,

    /// When the reservation expires
    pub expires_at: DateTime<Utc>,

    /// Reason for reservation
    pub reason: String,

    /// Additional developers (for shared reservations)
    pub collaborators: Vec<String>,

    /// Whether reservation is active
    pub active: bool,

    /// Release reason (if released)
    pub release_reason: Option<String>,

    /// When reservation was released
    pub released_at: Option<DateTime<Utc>>,
}

impl FeatureReservation {
    /// Create a new feature reservation
    pub fn new(
        project_id: &str,
        feature_name: &str,
        reserved_by: &str,
        reservation_type: ReservationType,
        duration_minutes: i64,
        reason: &str,
    ) -> Self {
        let now = Utc::now();
        let expires_at = now + Duration::minutes(duration_minutes);

        FeatureReservation {
            reservation_id: format!("res-{}-{}", project_id, now.timestamp_millis()),
            project_id: project_id.to_string(),
            feature_name: feature_name.to_string(),
            reserved_by: reserved_by.to_string(),
            reservation_type,
            reserved_at: now,
            expires_at,
            reason: reason.to_string(),
            collaborators: Vec::new(),
            active: true,
            release_reason: None,
            released_at: None,
        }
    }

    /// Check if reservation is expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Check if reservation is still valid
    pub fn is_valid(&self) -> bool {
        self.active && !self.is_expired()
    }

    /// Add a collaborator (for shared reservations)
    pub fn add_collaborator(&mut self, developer: String) -> MetadataResult<()> {
        if self.reservation_type != ReservationType::Shared {
            return Err(MetadataError::invalid(
                "Can only add collaborators to shared reservations",
            ));
        }

        if !self.collaborators.contains(&developer) {
            self.collaborators.push(developer);
        }

        Ok(())
    }

    /// Remove a collaborator
    pub fn remove_collaborator(&mut self, developer: &str) -> MetadataResult<()> {
        if self.reservation_type != ReservationType::Shared {
            return Err(MetadataError::invalid(
                "Can only remove collaborators from shared reservations",
            ));
        }

        self.collaborators.retain(|d| d != developer);
        Ok(())
    }

    /// Check if developer can modify
    pub fn can_modify(&self, developer: &str) -> bool {
        if !self.is_valid() {
            return false;
        }

        match self.reservation_type {
            ReservationType::Exclusive => self.reserved_by == developer,
            ReservationType::Shared => {
                self.reserved_by == developer || self.collaborators.contains(&developer.to_string())
            }
            ReservationType::Optimistic => true,
        }
    }

    /// Release the reservation
    pub fn release(&mut self, reason: &str) {
        self.active = false;
        self.release_reason = Some(reason.to_string());
        self.released_at = Some(Utc::now());
    }

    /// Extend the reservation
    pub fn extend(&mut self, additional_minutes: i64) -> MetadataResult<()> {
        if !self.active {
            return Err(MetadataError::invalid("Cannot extend inactive reservation"));
        }

        self.expires_at = self.expires_at + Duration::minutes(additional_minutes);
        Ok(())
    }
}

/// Feature reservation manager
pub struct FeatureReservationManager {
    /// Active reservations
    reservations: HashMap<String, FeatureReservation>,

    /// Default reservation duration (minutes)
    default_duration_minutes: i64,

    /// Maximum reservation duration (minutes)
    max_duration_minutes: i64,
}

impl FeatureReservationManager {
    /// Create a new feature reservation manager
    pub fn new(default_duration_minutes: i64, max_duration_minutes: i64) -> Self {
        FeatureReservationManager {
            reservations: HashMap::new(),
            default_duration_minutes,
            max_duration_minutes,
        }
    }

    /// Reserve a feature
    pub fn reserve_feature(
        &mut self,
        project_id: &str,
        feature_name: &str,
        developer: &str,
        reservation_type: ReservationType,
        reason: &str,
    ) -> MetadataResult<String> {
        // Check if feature is already reserved
        if let Some(existing) = self.find_active_reservation(project_id, feature_name) {
            if existing.reservation_type == ReservationType::Exclusive {
                return Err(MetadataError::conflict(format!(
                    "Feature {} is exclusively reserved by {}",
                    feature_name, existing.reserved_by
                )));
            }
        }

        let reservation = FeatureReservation::new(
            project_id,
            feature_name,
            developer,
            reservation_type,
            self.default_duration_minutes,
            reason,
        );

        let reservation_id = reservation.reservation_id.clone();
        self.reservations.insert(reservation_id.clone(), reservation);

        Ok(reservation_id)
    }

    /// Release a reservation
    pub fn release_reservation(&mut self, reservation_id: &str, reason: &str) -> MetadataResult<()> {
        let reservation = self
            .reservations
            .get_mut(reservation_id)
            .ok_or_else(|| MetadataError::not_found("Reservation not found"))?;

        reservation.release(reason);
        Ok(())
    }

    /// Extend a reservation
    pub fn extend_reservation(
        &mut self,
        reservation_id: &str,
        additional_minutes: i64,
    ) -> MetadataResult<()> {
        if additional_minutes > self.max_duration_minutes {
            return Err(MetadataError::invalid(
                "Extension exceeds maximum duration",
            ));
        }

        let reservation = self
            .reservations
            .get_mut(reservation_id)
            .ok_or_else(|| MetadataError::not_found("Reservation not found"))?;

        reservation.extend(additional_minutes)?;
        Ok(())
    }

    /// Add a collaborator to a shared reservation
    pub fn add_collaborator(
        &mut self,
        reservation_id: &str,
        developer: &str,
    ) -> MetadataResult<()> {
        let reservation = self
            .reservations
            .get_mut(reservation_id)
            .ok_or_else(|| MetadataError::not_found("Reservation not found"))?;

        reservation.add_collaborator(developer.to_string())?;
        Ok(())
    }

    /// Check if developer can modify a feature
    pub fn can_modify(
        &self,
        project_id: &str,
        feature_name: &str,
        developer: &str,
    ) -> bool {
        match self.find_active_reservation(project_id, feature_name) {
            Some(reservation) => reservation.can_modify(developer),
            None => true, // No reservation means anyone can modify
        }
    }

    /// Get active reservation for a feature
    pub fn get_active_reservation(
        &self,
        project_id: &str,
        feature_name: &str,
    ) -> Option<FeatureReservation> {
        self.find_active_reservation(project_id, feature_name)
    }

    /// List all active reservations for a project
    pub fn list_active_reservations(&self, project_id: &str) -> Vec<FeatureReservation> {
        self.reservations
            .values()
            .filter(|r| r.project_id == project_id && r.is_valid())
            .cloned()
            .collect()
    }

    /// List all reservations by developer
    pub fn list_developer_reservations(&self, developer: &str) -> Vec<FeatureReservation> {
        self.reservations
            .values()
            .filter(|r| r.reserved_by == developer && r.is_valid())
            .cloned()
            .collect()
    }

    /// Get reservation details
    pub fn get_reservation(&self, reservation_id: &str) -> MetadataResult<FeatureReservation> {
        self.reservations
            .get(reservation_id)
            .cloned()
            .ok_or_else(|| MetadataError::not_found("Reservation not found"))
    }

    /// Clean up expired reservations
    pub fn cleanup_expired_reservations(&mut self) {
        self.reservations.retain(|_, r| !r.is_expired() || r.active);
    }

    /// Find active reservation for a feature
    fn find_active_reservation(
        &self,
        project_id: &str,
        feature_name: &str,
    ) -> Option<FeatureReservation> {
        self.reservations
            .values()
            .find(|r| {
                r.project_id == project_id
                    && r.feature_name == feature_name
                    && r.is_valid()
            })
            .cloned()
    }
}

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
