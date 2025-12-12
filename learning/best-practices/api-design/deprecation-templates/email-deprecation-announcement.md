# Email Template: API Deprecation Announcement

## Subject Line Options

- "Action Required: API v1 Deprecation Notice"
- "Important: API v1 Will Be Sunset on [DATE]"
- "Migrate Your Integration: API v1 Deprecation Timeline"
- "API v1 Deprecation - Migration Guide Included"

## Email Body

---

**Subject: Action Required: API v1 Deprecation Notice**

Dear [API User/Developer],

We are writing to inform you that **API v1 will be deprecated and sunset** on the following dates:

### Important Dates

| Date | Event |
|------|-------|
| **January 15, 2025** | Deprecation Announced |
| **June 1, 2025** | Sunset Date (no new requests accepted) |
| **June 15, 2025** | Final Removal (endpoints removed) |

### What This Means

- **Now - June 1, 2025**: API v1 continues to work but is no longer recommended
- **June 1 - June 15, 2025**: API v1 will return deprecation warnings
- **After June 15, 2025**: API v1 endpoints will be removed and return 410 Gone

### Why Are We Deprecating v1?

API v1 was designed for an earlier version of our platform. API v2 provides:

- ✅ Better performance (50% faster)
- ✅ Enhanced features (filtering, sorting, pagination)
- ✅ Improved security (OAuth2, rate limiting)
- ✅ Cleaner API design
- ✅ Better error handling

### What You Need to Do

**Step 1: Review the Migration Guide**

- Read our comprehensive migration guide: [https://docs.example.com/migration-v1-to-v2](https://docs.example.com/migration-v1-to-v2)
- Review code examples: [https://github.com/example/api-examples](https://github.com/example/api-examples)

**Step 2: Update Your Integration**

- Change API endpoint from `/api/v1/` to `/api/v2/`
- Update request/response handling for new format
- Test thoroughly in your development environment

**Step 3: Deploy Your Changes**

- Deploy updated code before June 1, 2025
- Monitor for any issues
- Contact support if you encounter problems

### Migration Example

**Before (v1):**

```bash
curl -X GET https://api.example.com/api/v1/users
```

**After (v2):**

```bash
curl -X GET https://api.example.com/api/v2/users \
  -H "Accept-Version: 2"
```

### Key Differences

| Feature | v1 | v2 |
|---------|----|----|
| Pagination | Not supported | Supported (page, size) |
| Response Format | Simple array | Wrapped with metadata |
| Error Codes | Generic | Specific error codes |
| Authentication | API Key | Bearer Token |
| Rate Limiting | None | 100 req/min |

### Support & Questions

We're here to help! If you have questions or need assistance:

- **Documentation**: [https://docs.example.com/api](https://docs.example.com/api)
- **Migration Guide**: [https://docs.example.com/migration-v1-to-v2](https://docs.example.com/migration-v1-to-v2)
- **Code Examples**: [https://github.com/example/api-examples](https://github.com/example/api-examples)
- **Email Support**: [api-support@example.com](mailto:api-support@example.com)
- **Slack Community**: [https://slack.example.com](https://slack.example.com)

### Timeline Milestones

- **February 15, 2025**: First reminder email
- **April 15, 2025**: Second reminder email
- **May 15, 2025**: Final reminder email
- **June 1, 2025**: Sunset date - v1 stops accepting new requests
- **June 15, 2025**: Final removal - v1 endpoints removed

### Frequently Asked Questions

**Q: Do I have to migrate?**
A: Yes, API v1 will be removed on June 15, 2025. Migration is required.

**Q: How long will migration take?**
A: Most integrations can be migrated in 1-2 hours. Complex integrations may take longer.

**Q: Will my API key still work?**
A: API keys will continue to work, but you'll need to update your endpoint URLs and request format.

**Q: What if I need more time?**
A: Contact us at [api-support@example.com](mailto:api-support@example.com) to discuss your situation.

**Q: Will there be any downtime?**
A: No, v1 and v2 will run in parallel until the sunset date.

### Next Steps

1. ✅ Read this email carefully
2. ✅ Review the migration guide
3. ✅ Update your integration
4. ✅ Test in development
5. ✅ Deploy to production before June 1, 2025

We appreciate your business and look forward to supporting you with API v2!

Best regards,

**[Your Name]**  
API Team  
[Company Name]

---

**P.S.** If you have any questions or concerns, please don't hesitate to reach out to us at [api-support@example.com](mailto:api-support@example.com). We're here to help make your migration as smooth as possible.

---

## Email Variants

### Variant 1: Urgent/Final Notice (30 days before sunset)

**Subject: URGENT: API v1 Sunset in 30 Days - Action Required**

Dear [API User],

This is a final notice that API v1 will be **removed in 30 days** on June 15, 2025.

If you have not already migrated to API v2, please do so immediately:

- Migration Guide: [https://docs.example.com/migration-v1-to-v2](https://docs.example.com/migration-v1-to-v2)
- Support: [api-support@example.com](mailto:api-support@example.com)

After June 15, 2025, all v1 endpoints will return 410 Gone.

### Variant 2: Friendly Reminder (3 months before sunset)

**Subject: Reminder: Migrate to API v2 by June 1, 2025**

Dear [API User],

We wanted to remind you that API v1 will be sunset on June 1, 2025.

If you haven't already, now is a great time to migrate to API v2:

- Migration Guide: [https://docs.example.com/migration-v1-to-v2](https://docs.example.com/migration-v1-to-v2)
- Code Examples: [https://github.com/example/api-examples](https://github.com/example/api-examples)

We're here to help if you have any questions!

### Variant 3: Post-Sunset Notification

**Subject: API v1 Has Been Removed - Update Required**

Dear [API User],

API v1 has been removed as of June 15, 2025.

If you're still using v1, your integration is now broken. Please migrate to API v2 immediately:

- Migration Guide: [https://docs.example.com/migration-v1-to-v2](https://docs.example.com/migration-v1-to-v2)
- Support: [api-support@example.com](mailto:api-support@example.com)

We apologize for any inconvenience and are here to help.
