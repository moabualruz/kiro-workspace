# Email and PDF Branding

## Overview

Email and PDF documents are critical touchpoints for tenant branding. This guide covers template customization, dynamic content, watermarks, and personalization strategies.

## Email Template Branding

### Template Structure

```html
<!-- templates/email/base.html -->
<!DOCTYPE html>
<html>
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <style>
      :root {
        --color-primary: {{ theme.colors.primary }};
        --color-secondary: {{ theme.colors.secondary }};
        --color-text: {{ theme.colors.text }};
        --color-background: {{ theme.colors.background }};
        --font-family: {{ theme.typography.fontFamily }};
      }

      body {
        font-family: var(--font-family), sans-serif;
        color: var(--color-text);
        background-color: var(--color-background);
      }

      .header {
        background-color: var(--color-primary);
        padding: 20px;
        text-align: center;
      }

      .logo {
        max-width: 200px;
        height: auto;
      }

      .content {
        padding: 20px;
      }

      .footer {
        background-color: var(--color-background);
        border-top: 1px solid #ddd;
        padding: 20px;
        text-align: center;
        font-size: 12px;
        color: #666;
      }

      .button {
        background-color: var(--color-primary);
        color: white;
        padding: 12px 24px;
        text-decoration: none;
        border-radius: 4px;
        display: inline-block;
      }
    </style>
  </head>
  <body>
    <table width="100%" cellpadding="0" cellspacing="0">
      <tr>
        <td class="header">
          <img src="{{ theme.branding.logoUrl }}" alt="{{ theme.branding.brandName }}" class="logo" />
        </td>
      </tr>
      <tr>
        <td class="content">
          {% block content %}{% endblock %}
        </td>
      </tr>
      <tr>
        <td class="footer">
          <p>&copy; {{ year }} {{ theme.branding.brandName }}. All rights reserved.</p>
          <p>
            <a href="{{ unsubscribeUrl }}">Unsubscribe</a> |
            <a href="{{ preferencesUrl }}">Preferences</a>
          </p>
        </td>
      </tr>
    </table>
  </body>
</html>
```

### Dynamic Content

```typescript
// lib/email-service.ts

interface EmailTemplate {
  id: string;
  name: string;
  subject: string;
  htmlTemplate: string;
  textTemplate: string;
  variables: string[];
}

interface EmailContext {
  tenantId: string;
  recipientEmail: string;
  recipientName: string;
  [key: string]: any;
}

class EmailService {
  async sendEmail(
    templateId: string,
    context: EmailContext
  ): Promise<void> {
    const template = await this.getTemplate(templateId);
    const theme = await this.getTheme(context.tenantId);

    // Render template with context and theme
    const subject = this.renderTemplate(template.subject, { ...context, theme });
    const html = this.renderTemplate(template.htmlTemplate, { ...context, theme });
    const text = this.renderTemplate(template.textTemplate, { ...context, theme });

    // Send email
    await this.emailProvider.send({
      to: context.recipientEmail,
      subject,
      html,
      text,
      from: `noreply@${this.getTenantDomain(context.tenantId)}`,
    });
  }

  private renderTemplate(template: string, context: any): string {
    // Use template engine (Handlebars, Nunjucks, etc.)
    return Handlebars.compile(template)(context);
  }

  private getTenantDomain(tenantId: string): string {
    // Get tenant's custom domain or subdomain
    return `${tenantId}.example.com`;
  }
}
```

### Email Template Examples

```html
<!-- templates/email/welcome.html -->
<h1>Welcome to {{ theme.branding.brandName }}!</h1>

<p>Hi {{ recipientName }},</p>

<p>Thank you for signing up. We're excited to have you on board!</p>

<p>
  <a href="{{ activationUrl }}" class="button">Activate Your Account</a>
</p>

<p>
  If you didn't create this account, please
  <a href="{{ supportUrl }}">contact support</a>.
</p>
```

```html
<!-- templates/email/invoice.html -->
<h2>Invoice #{{ invoiceNumber }}</h2>

<p>Hi {{ recipientName }},</p>

<p>Your invoice for {{ invoiceDate | date: 'MMMM DD, YYYY' }} is ready.</p>

<table width="100%" cellpadding="10" cellspacing="0" style="border-collapse: collapse;">
  <thead>
    <tr style="background-color: var(--color-primary); color: white;">
      <th>Description</th>
      <th>Quantity</th>
      <th>Unit Price</th>
      <th>Total</th>
    </tr>
  </thead>
  <tbody>
    {% for item in invoiceItems %}
    <tr style="border-bottom: 1px solid #ddd;">
      <td>{{ item.description }}</td>
      <td>{{ item.quantity }}</td>
      <td>${{ item.unitPrice | currency }}</td>
      <td>${{ item.total | currency }}</td>
    </tr>
    {% endfor %}
  </tbody>
  <tfoot>
    <tr style="font-weight: bold;">
      <td colspan="3">Total:</td>
      <td>${{ invoiceTotal | currency }}</td>
    </tr>
  </tfoot>
</table>

<p>
  <a href="{{ invoiceUrl }}" class="button">View Full Invoice</a>
</p>
```

## PDF Branding

### PDF Generation

```typescript
// lib/pdf-service.ts

import PDFDocument from 'pdfkit';
import { Readable } from 'stream';

interface PDFOptions {
  title: string;
  author: string;
  subject: string;
  theme: Theme;
  content: PDFContent;
}

interface PDFContent {
  title: string;
  sections: PDFSection[];
  footer?: string;
}

interface PDFSection {
  heading?: string;
  content: string;
  table?: PDFTable;
}

interface PDFTable {
  headers: string[];
  rows: string[][];
}

class PDFService {
  async generatePDF(options: PDFOptions): Promise<Buffer> {
    const doc = new PDFDocument({
      size: 'A4',
      margin: 50,
    });

    // Add header with logo
    this.addHeader(doc, options.theme);

    // Add title
    doc.fontSize(24).font('Helvetica-Bold').text(options.content.title, { align: 'center' });
    doc.moveDown();

    // Add sections
    for (const section of options.content.sections) {
      if (section.heading) {
        doc.fontSize(14).font('Helvetica-Bold').text(section.heading);
        doc.moveDown(0.5);
      }

      doc.fontSize(11).font('Helvetica').text(section.content);
      doc.moveDown();

      if (section.table) {
        this.addTable(doc, section.table, options.theme);
        doc.moveDown();
      }
    }

    // Add footer
    this.addFooter(doc, options.theme, options.content.footer);

    // Add watermark
    this.addWatermark(doc, options.theme);

    return new Promise((resolve, reject) => {
      const chunks: Buffer[] = [];
      doc.on('data', (chunk) => chunks.push(chunk));
      doc.on('end', () => resolve(Buffer.concat(chunks)));
      doc.on('error', reject);
      doc.end();
    });
  }

  private addHeader(doc: PDFDocument, theme: Theme): void {
    // Add logo
    if (theme.branding.logoUrl) {
      doc.image(theme.branding.logoUrl, 50, 50, { width: 100 });
    }

    // Add tenant name
    doc.fontSize(16).font('Helvetica-Bold').text(theme.branding.brandName, 160, 50);

    // Add horizontal line
    doc.moveTo(50, 120).lineTo(550, 120).stroke(theme.colors.primary);
    doc.moveDown(2);
  }

  private addTable(doc: PDFDocument, table: PDFTable, theme: Theme): void {
    const columnWidth = 100;
    const rowHeight = 25;
    const startX = 50;
    let startY = doc.y;

    // Draw header
    doc.fillColor(theme.colors.primary).rect(startX, startY, 500, rowHeight).fill();
    doc.fillColor('white').fontSize(10).font('Helvetica-Bold');

    for (let i = 0; i < table.headers.length; i++) {
      doc.text(table.headers[i], startX + i * columnWidth + 5, startY + 5, {
        width: columnWidth - 10,
      });
    }

    startY += rowHeight;

    // Draw rows
    doc.fillColor('black').font('Helvetica');
    for (const row of table.rows) {
      for (let i = 0; i < row.length; i++) {
        doc.text(row[i], startX + i * columnWidth + 5, startY + 5, {
          width: columnWidth - 10,
        });
      }
      startY += rowHeight;
    }

    doc.y = startY;
  }

  private addFooter(doc: PDFDocument, theme: Theme, customFooter?: string): void {
    const footerY = doc.page.height - 50;

    // Add horizontal line
    doc.moveTo(50, footerY - 20).lineTo(550, footerY - 20).stroke('#ccc');

    // Add footer text
    doc.fontSize(9).fillColor('#666').text(customFooter || `© ${new Date().getFullYear()} ${theme.branding.brandName}`, 50, footerY, {
      align: 'center',
    });
  }

  private addWatermark(doc: PDFDocument, theme: Theme): void {
    // Add watermark to each page
    const pages = doc.bufferedPageRange().count;

    for (let i = 0; i < pages; i++) {
      doc.switchToPage(i);

      doc.opacity(0.1).fontSize(60).font('Helvetica-Bold').text('CONFIDENTIAL', 100, 300, {
        angle: 45,
        align: 'center',
      });

      doc.opacity(1);
    }
  }
}
```

### Dynamic Watermarks

```typescript
interface WatermarkConfig {
  text: string;
  opacity: number;
  angle: number;
  color: string;
  fontSize: number;
}

class DynamicWatermarkService {
  generateWatermark(config: WatermarkConfig): string {
    // Generate SVG watermark
    return `
      <svg width="100%" height="100%" xmlns="http://www.w3.org/2000/svg">
        <defs>
          <style>
            .watermark {
              font-size: ${config.fontSize}px;
              font-weight: bold;
              fill: ${config.color};
              opacity: ${config.opacity};
              transform: rotate(${config.angle}deg);
            }
          </style>
        </defs>
        <text x="50%" y="50%" class="watermark" text-anchor="middle">
          ${config.text}
        </text>
      </svg>
    `;
  }

  addDynamicWatermark(
    pdfDoc: PDFDocument,
    config: WatermarkConfig
  ): void {
    const watermarkSvg = this.generateWatermark(config);
    // Add SVG to PDF
  }
}
```

## Personalization

### Variable Substitution

```typescript
interface PersonalizationContext {
  recipientName: string;
  recipientEmail: string;
  organizationName: string;
  invoiceNumber: string;
  invoiceDate: Date;
  invoiceAmount: number;
  [key: string]: any;
}

class PersonalizationEngine {
  substitute(template: string, context: PersonalizationContext): string {
    let result = template;

    // Replace simple variables
    Object.entries(context).forEach(([key, value]) => {
      const regex = new RegExp(`{{\\s*${key}\\s*}}`, 'g');
      result = result.replace(regex, String(value));
    });

    // Replace formatted variables
    result = result.replace(/{{(\w+)\s*\|\s*(\w+)(?::(.+?))?}}/g, (match, variable, filter, args) => {
      const value = context[variable];
      return this.applyFilter(value, filter, args);
    });

    return result;
  }

  private applyFilter(value: any, filter: string, args?: string): string {
    switch (filter) {
      case 'uppercase':
        return String(value).toUpperCase();
      case 'lowercase':
        return String(value).toLowerCase();
      case 'capitalize':
        return String(value).charAt(0).toUpperCase() + String(value).slice(1);
      case 'currency':
        return new Intl.NumberFormat('en-US', {
          style: 'currency',
          currency: args || 'USD',
        }).format(Number(value));
      case 'date':
        return new Intl.DateTimeFormat('en-US').format(new Date(value));
      default:
        return String(value);
    }
  }
}
```

## Compliance and Security

### GDPR Compliance

```typescript
interface EmailPreferences {
  marketingEmails: boolean;
  transactionalEmails: boolean;
  weeklyDigest: boolean;
  unsubscribeToken: string;
}

class EmailComplianceService {
  generateUnsubscribeLink(email: string, token: string): string {
    return `https://example.com/unsubscribe?email=${encodeURIComponent(email)}&token=${token}`;
  }

  generatePreferencesLink(email: string, token: string): string {
    return `https://example.com/email-preferences?email=${encodeURIComponent(email)}&token=${token}`;
  }

  addComplianceHeaders(email: EmailMessage): void {
    email.headers['List-Unsubscribe'] = `<${email.unsubscribeUrl}>`;
    email.headers['List-Unsubscribe-Post'] = 'List-Unsubscribe=One-Click';
  }
}
```

### Email Authentication

```typescript
class EmailAuthenticationService {
  async setupSPF(domain: string): Promise<string> {
    return `v=spf1 include:sendgrid.net ~all`;
  }

  async setupDKIM(domain: string): Promise<{ selector: string; publicKey: string }> {
    // Generate DKIM keys
    return {
      selector: 'default',
      publicKey: '...', // Public key for DNS record
    };
  }

  async setupDMARC(domain: string): Promise<string> {
    return `v=DMARC1; p=quarantine; rua=mailto:dmarc@${domain}`;
  }
}
```

## Best Practices

1. **Responsive Design**: Ensure emails render well on all devices
2. **Test Rendering**: Test emails in multiple email clients
3. **Accessibility**: Use semantic HTML and alt text for images
4. **Unsubscribe**: Always include easy unsubscribe option
5. **Authentication**: Implement SPF, DKIM, DMARC
6. **Personalization**: Use recipient data for personalization
7. **Compliance**: Follow GDPR, CAN-SPAM, CASL regulations
8. **Performance**: Optimize images and minimize file size
9. **Branding**: Maintain consistent branding across all emails
10. **Tracking**: Implement click and open tracking (with consent)

## References

- [Email Template Best Practices](https://www.mailgun.com/blog/email/email-template-best-practices/)
- [PDF Generation Libraries](https://pdfkit.org/)
- [Email Authentication Standards](https://www.dmarcian.com/)
- [GDPR Email Compliance](https://gdpr-info.eu/)
- [CAN-SPAM Act](https://www.ftc.gov/business-guidance/resources/can-spam-act-compliance-guide-business)
