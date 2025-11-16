# API Deprecation Announcement Templates

This directory contains templates for communicating API deprecations to your users.

## Contents

- **[email-deprecation-announcement.md](email-deprecation-announcement.md)** - Email template for deprecation announcements
- **[blog-post-deprecation.md](blog-post-deprecation.md)** - Blog post template for deprecation announcements
- **[migration-guide-template.md](migration-guide-template.md)** - Migration guide template
- **[deprecation-notice-header.md](deprecation-notice-header.md)** - HTTP header deprecation notice template

## Usage

1. Choose the appropriate template for your communication channel
2. Customize with your API details
3. Include specific timelines and migration paths
4. Send to all affected users
5. Update documentation with deprecation notices

## Best Practices

- **Announce Early**: Give at least 6 months notice
- **Be Clear**: Explain why the API is being deprecated
- **Provide Examples**: Show migration code examples
- **Offer Support**: Provide contact information for questions
- **Use Multiple Channels**: Email, blog, documentation, headers
- **Track Progress**: Monitor migration progress
- **Extend if Needed**: Be flexible if many users need more time

## Timeline Example

```
Month 1-2: Announcement
- Send email to all users
- Post blog announcement
- Update documentation

Month 3-12: Migration Period
- Provide support
- Share migration guides
- Track progress

Month 12+: Sunset Phase
- Reduce support
- Send final reminders
- Prepare for removal

Month 18+: Removal
- Remove endpoints
- Archive documentation
- Communicate completion
```
