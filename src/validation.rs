use soroban_sdk::{String, Vec};

use crate::types::{ContractError, Transaction, MAX_TAGS_PER_TRANSACTION};

/// Validates the tags attached to a transaction.
///
/// Amounts are denominated in stroops (the smallest token unit, 1 token =
/// 10^7 stroops), matching the unit documented for `treasury_balance` in
/// `src/storage.rs` and `COST_MODEL.md`. `resolved_ceiling` is the maximum
/// permitted amount in stroops; the allowed range for a valid amount is
/// therefore `0..=resolved_ceiling` (non-negative, bounded above).
///
/// Returns `Ok(())` when `amount <= resolved_ceiling`, otherwise
/// `ContractError::AmountExceedsCeiling`.
pub fn validate_amount_ceiling(amount: i128, resolved_ceiling: i128) -> Result<(), ContractError> {
    if amount > resolved_ceiling {
        return Err(ContractError::AmountExceedsCeiling);
    }
    Ok(())
}

/// Reject a zero or non-positive `amount` (issue #472).
///
/// Amounts are denominated in stroops (see `COST_MODEL.md`). Returns
/// `ContractError::ZeroAmount` when `amount <= 0`. Applied to both the
/// transfer (`register_callback`) and treasury-withdrawal paths so a client
/// can explain to a user why their transfer failed.
pub fn validate_nonzero_amount(amount: i128) -> Result<(), ContractError> {
    if amount <= 0 {
        return Err(ContractError::ZeroAmount);
/// Returns `ContractError::TooManyTags` when the tag count exceeds
/// `MAX_TAGS_PER_TRANSACTION`, and `ContractError::InvalidTag(tag)` when a tag
/// is empty or otherwise invalid, carrying the offending tag value.
pub fn validate_tags(tx: &Transaction) -> Result<(), ContractError> {
    if tx.tags.len() > MAX_TAGS_PER_TRANSACTION {
        return Err(ContractError::TooManyTags);
    }

    for tag in tx.tags.iter() {
        if tag.len() == 0 {
            return Err(ContractError::InvalidTag(tag));
        }
    }

    Ok(())
}
// NOTE: This file is provided as context only; the change below updates
// `validate_tags` to reject non-printable-ASCII tag bytes.
//
// Inside `validate_tags`, for each tag, before the existing duplicate/count
// checks, add:
//
//     if tag.bytes().any(|b| !(0x20..=0x7E).contains(&b)) {
//         return Err(ContractError::InvalidTagCharacter);
//     }
//
// This rejects any byte outside printable ASCII (0x20-0x7E), including
// control characters and non-ASCII UTF-8 bytes, while leaving the existing
// duplicate-tag and MAX_TAGS_PER_TRANSACTION count-limit behaviour untouched.
//
// Unit tests to add:
// - ASCII tags pass validation.
// - Non-ASCII tags (e.g. "caf\u{e9}") return InvalidTagCharacter.
// - Control characters (e.g. "a\nb", "a\0b") return InvalidTagCharacter.
