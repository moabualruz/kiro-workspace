# Requirements Discovery: From Idea to Specification

## Overview

Before writing requirements, you must first understand the problem space through systematic discovery and research. This guide provides a structured approach to transforming vague ideas into clear, actionable requirements.

## The Discovery Process

### Phase 0: Pre-Requirements Research

**Purpose**: Understand the problem before attempting to solve it

**Duration**: 20-40% of total requirements time

**Output**: Discovery document with findings, not requirements yet

## Step 1: Understand the Problem Space

### 1.1 Define the Core Problem

**Questions to Answer**:
- What problem are we trying to solve?
- Who experiences this problem?
- When does this problem occur?
- Why is this a problem worth solving?
- What happens if we don't solve it?

**Example**:
```
Idea: "We need user authentication"

Problem Space Analysis:
- Problem: Users cannot securely access their accounts
- Who: End users of the e-commerce platform
- When: Every time they want to view orders or make purchases
- Why: Security risk, regulatory compliance (GDPR), business requirement
- Impact: Cannot launch product without it, legal liability
```

### 1.2 Identify Stakeholders

**Stakeholder Categories**:
1. **Primary Users**: Who will directly use the feature?
2. **Secondary Users**: Who will be indirectly affected?
3. **Business Stakeholders**: Who has business interest?
4. **Technical Stakeholders**: Who will build/maintain it?
5. **Compliance Stakeholders**: Who ensures regulatory compliance?

**For Each Stakeholder, Document**:
- Role and responsibilities
- Goals and objectives
- Pain points and frustrations
- Success criteria
- Constraints and limitations

**Example**:
```
Feature: User Authentication

Primary Users:
- End customers (need secure access)
- Customer support (need to help with login issues)

Secondary Users:
- Marketing team (need user data for campaigns)
- Analytics team (need login metrics)

Business Stakeholders:
- Product Manager (owns feature success)
- Legal team (ensures compliance)

Technical Stakeholders:
- Backend developers (implement auth)
- Frontend developers (implement UI)
- DevOps (deploy and monitor)
- Security team (audit implementation)
```


### 1.3 Analyze the Domain

**Domain Analysis Questions**:
- What industry/domain are we in?
- What are the standard practices in this domain?
- What terminology is used in this domain?
- What regulations apply to this domain?
- What are common patterns in this domain?

**Research Activities**:
1. **Industry Research**
   - Read industry publications
   - Study competitor solutions
   - Review industry standards
   - Understand regulatory requirements

2. **Domain Vocabulary**
   - Create glossary of domain terms
   - Identify synonyms and ambiguous terms
   - Define technical vs. business terminology
   - Document acronyms and abbreviations

3. **Domain Patterns**
   - Identify common workflows
   - Understand typical user journeys
   - Study existing solutions
   - Learn from best practices

**Example**:
```
Domain: E-Commerce Authentication

Industry Standards:
- OAuth 2.0 / OpenID Connect
- OWASP authentication guidelines
- PCI DSS for payment systems

Regulations:
- GDPR (EU data protection)
- CCPA (California privacy)
- SOC 2 (security compliance)

Common Patterns:
- Email + password authentication
- Social login (Google, Facebook)
- Two-factor authentication (2FA)
- Password reset via email
- "Remember me" functionality

Domain Vocabulary:
- Authentication vs. Authorization
- Session vs. Token
- MFA (Multi-Factor Authentication)
- SSO (Single Sign-On)
```

## Step 2: Elicitation Techniques

### 2.1 Interviews

**Purpose**: Gather detailed information from stakeholders

**Best Practices**:
- Prepare questions in advance
- Ask open-ended questions
- Listen more than you talk
- Document answers immediately
- Follow up on unclear points

**Question Framework**:

**Current State Questions**:
- How do you currently handle [process]?
- What tools do you use today?
- What works well in the current system?
- What frustrates you about the current approach?

**Future State Questions**:
- What would an ideal solution look like?
- What must the system do?
- What should the system do?
- What could the system do?

**Constraint Questions**:
- What are the technical constraints?
- What are the budget constraints?
- What are the timeline constraints?
- What are the regulatory constraints?

**Example Interview**:
```
Interviewing: Product Manager

Q: How do users currently log in?
A: We don't have authentication yet. Users can access everything without logging in.

Q: What problems does this cause?
A: We can't personalize experiences, track orders, or comply with data regulations.

Q: What must the authentication system do?
A: Must securely verify user identity, protect user data, comply with GDPR.

Q: What should it do?
A: Should support social login, remember users, allow password reset.

Q: What could it do?
A: Could support biometric authentication, single sign-on with partners.

Q: What are the constraints?
A: Must launch in 3 months, budget for standard solutions only, must work on mobile.
```


### 2.2 Document Analysis

**Purpose**: Learn from existing documentation

**Documents to Review**:
- Business requirements documents
- Existing system documentation
- User manuals and guides
- Support tickets and bug reports
- Analytics and usage data
- Competitor documentation
- Industry standards and regulations

**What to Extract**:
- Explicit requirements (stated directly)
- Implicit requirements (implied but not stated)
- Constraints and limitations
- Success metrics
- Common issues and pain points

**Example**:
```
Analyzing: Support Tickets

Finding: 40% of tickets are "forgot password"
Implication: Password reset must be easy and reliable

Finding: Users complain about "too many passwords"
Implication: Consider social login or SSO

Finding: Security concerns about password storage
Implication: Must use industry-standard encryption (bcrypt)
```

### 2.3 Observation and User Research

**Purpose**: Understand actual user behavior

**Techniques**:
1. **User Observation**
   - Watch users perform tasks
   - Note pain points and workarounds
   - Identify inefficiencies
   - Document actual vs. intended behavior

2. **User Journey Mapping**
   - Map current user journeys
   - Identify touchpoints
   - Note emotions and frustrations
   - Find opportunities for improvement

3. **Competitive Analysis** (see detailed section below)
   - Study competitor solutions
   - Analyze open-source alternatives
   - Identify best practices and patterns
   - Note unique features and differentiators
   - Understand market expectations
   - Learn from competitor mistakes

**Example**:
```
Observing: User trying to access account

Steps Observed:
1. User navigates to login page
2. User can't remember password
3. User clicks "Forgot Password"
4. User doesn't receive email (spam folder)
5. User gives up and creates new account
6. Now user has duplicate accounts

Insights:
- Password reset must be reliable
- Email delivery must be monitored
- Consider alternative recovery methods
- Prevent duplicate account creation
```

### 2.4 Brainstorming and Workshops

**Purpose**: Generate ideas collaboratively

**Workshop Structure**:
1. **Problem Definition** (15 min)
   - Present the problem
   - Align on goals
   - Set constraints

2. **Idea Generation** (30 min)
   - Brainstorm solutions
   - No criticism allowed
   - Quantity over quality
   - Build on others' ideas

3. **Idea Clustering** (15 min)
   - Group similar ideas
   - Identify themes
   - Find patterns

4. **Prioritization** (20 min)
   - Vote on ideas
   - Assess feasibility
   - Identify must-haves

5. **Action Items** (10 min)
   - Document decisions
   - Assign follow-ups
   - Schedule next steps

**Example Output**:
```
Workshop: Authentication Features

Must-Have (P0):
- Email + password login
- Password reset via email
- Secure password storage
- Session management

Should-Have (P1):
- Social login (Google, Facebook)
- Two-factor authentication
- Remember me functionality

Could-Have (P2):
- Biometric authentication
- Single sign-on with partners
- Passwordless login (magic links)
```


## Step 3: Competitive and Market Analysis

### 3.1 Competitive Analysis Framework

**Purpose**: Learn from existing solutions to inform your requirements

**Why It Matters**:
- Avoid reinventing the wheel
- Learn from others' mistakes
- Identify market expectations
- Find gaps and opportunities
- Understand best practices
- Discover innovative approaches

#### 3.1.1 Identify Competitors

**Categories of Competitors**:

**1. Direct Competitors**
- Same problem, same market
- Direct feature overlap
- Same target users

**2. Indirect Competitors**
- Similar problem, different approach
- Partial feature overlap
- Adjacent markets

**3. Open-Source Alternatives**
- Free/open solutions
- Community-driven
- Often well-documented

**4. Legacy/Incumbent Solutions**
- Established players
- Large market share
- May be outdated

**Example**:
```
Feature: User Authentication

Direct Competitors:
- Auth0 (commercial, full-featured)
- Okta (enterprise, comprehensive)
- Firebase Auth (Google, mobile-focused)

Indirect Competitors:
- AWS Cognito (cloud-native)
- Azure AD B2C (Microsoft ecosystem)
- Keycloak (open-source, self-hosted)

Open-Source Alternatives:
- Passport.js (Node.js library)
- NextAuth.js (Next.js integration)
- Supabase Auth (open-source Firebase alternative)

Legacy Solutions:
- LDAP/Active Directory
- Custom session-based auth
- Basic HTTP authentication
```

#### 3.1.2 Feature Comparison Matrix

**Create a Detailed Comparison**:

| Feature | Auth0 | Firebase | Keycloak | Passport.js | Our Requirements |
|---------|-------|----------|----------|-------------|------------------|
| Email/Password | ✅ | ✅ | ✅ | ✅ | Must Have |
| Social Login | ✅ | ✅ | ✅ | ✅ | Should Have |
| 2FA/MFA | ✅ | ✅ | ✅ | ❌ | Should Have |
| Passwordless | ✅ | ❌ | ✅ | ❌ | Could Have |
| SSO | ✅ | ❌ | ✅ | ❌ | Won't Have |
| Custom UI | Limited | Limited | ✅ | ✅ | Must Have |
| Self-Hosted | ❌ | ❌ | ✅ | ✅ | Must Have |
| Pricing | $$$$ | $$ | Free | Free | Budget: $$ |
| Setup Time | 1 day | 1 day | 1 week | 2 weeks | Timeline: 3 months |
| Scalability | Excellent | Excellent | Good | DIY | Need: 10k users |
| Documentation | Excellent | Good | Good | Excellent | Important |
| Community | Large | Large | Medium | Large | Important |

**Analysis**:
- Auth0/Firebase: Feature-rich but expensive and not self-hosted
- Keycloak: Good balance, open-source, but complex setup
- Passport.js: Maximum flexibility, requires more development
- **Decision**: Start with Passport.js for MVP, consider Keycloak for scale

#### 3.1.3 Deep Dive Analysis

**For Each Major Competitor, Document**:

**1. Strengths**
- What do they do well?
- What features are innovative?
- What do users love?
- What is their competitive advantage?

**2. Weaknesses**
- What do they do poorly?
- What features are missing?
- What do users complain about?
- What are their limitations?

**3. User Experience**
- How easy is onboarding?
- How intuitive is the interface?
- How good is the documentation?
- How responsive is support?

**4. Technical Implementation**
- What technologies do they use?
- How is it architected?
- What are the performance characteristics?
- How do they handle edge cases?

**5. Pricing and Business Model**
- How do they charge?
- What are the pricing tiers?
- What's included in free tier?
- What are the hidden costs?

**Example Deep Dive**:
```
Competitor: Auth0

Strengths:
- Extremely easy to integrate (< 1 hour)
- Comprehensive documentation
- Handles all edge cases
- Excellent developer experience
- Pre-built UI components
- Strong security defaults

Weaknesses:
- Expensive at scale ($$$$ for 10k users)
- Vendor lock-in
- Limited customization of UI
- Cannot self-host
- Complex pricing structure

User Experience:
- Onboarding: Excellent (guided tutorials)
- Interface: Clean, modern, intuitive
- Documentation: Best-in-class
- Support: Responsive (paid plans)

Technical Implementation:
- OAuth 2.0 / OpenID Connect
- JWT tokens
- Microservices architecture
- Global CDN for low latency
- 99.99% uptime SLA

Pricing:
- Free: 7,000 users
- Essentials: $35/month + $0.05/user
- Professional: $240/month + $0.05/user
- Enterprise: Custom pricing

Lessons for Our Requirements:
✅ Adopt: OAuth 2.0 standard, JWT tokens
✅ Learn from: Excellent documentation approach
✅ Improve on: Self-hosting option, transparent pricing
❌ Avoid: Vendor lock-in, complex pricing
```

#### 3.1.4 Open-Source Investigation

**Why Open-Source Matters**:
- See actual implementation code
- Learn architectural patterns
- Understand edge case handling
- Identify common pitfalls
- Reuse battle-tested logic
- Contribute back to community

**How to Investigate**:

**1. Find Relevant Projects**
```
Search on:
- GitHub (code search, trending)
- GitLab (open-source projects)
- SourceForge (legacy projects)
- npm/PyPI/Maven (package registries)
- Awesome Lists (curated collections)
```

**2. Evaluate Project Quality**
```
Check:
- Stars/Forks (popularity)
- Recent commits (active maintenance)
- Open issues (problem areas)
- Closed issues (responsiveness)
- Contributors (community health)
- Documentation (completeness)
- Test coverage (quality)
- License (usage rights)
```

**3. Study the Code**
```
Look for:
- Architecture patterns
- Error handling approaches
- Security implementations
- Performance optimizations
- Edge case handling
- Configuration options
- Extension points
```

**4. Read Issues and Discussions**
```
Learn from:
- Common problems users face
- Feature requests (unmet needs)
- Bug reports (what breaks)
- Design discussions (trade-offs)
- Migration guides (breaking changes)
```

**Example Open-Source Analysis**:
```
Project: Passport.js (Node.js authentication)

Repository: https://github.com/jaredhanson/passport
Stars: 22k+ | Forks: 1.2k+ | Active: Yes

Quality Assessment:
✅ Very popular (22k stars)
✅ Active maintenance (recent commits)
✅ Large community (1.2k forks)
✅ Excellent documentation
✅ 500+ strategies available
⚠️ Some strategies unmaintained
⚠️ Complex for beginners

Code Analysis:
- Strategy pattern for auth methods
- Middleware-based architecture
- Session serialization/deserialization
- Flexible and extensible
- Well-tested core
- Clean separation of concerns

Common Issues (from GitHub):
- Session management confusion (100+ issues)
- Strategy compatibility problems
- TypeScript definitions incomplete
- Documentation could be better for advanced use

Lessons Learned:
✅ Adopt: Strategy pattern for flexibility
✅ Learn from: Middleware architecture
✅ Improve on: Better TypeScript support
✅ Improve on: Clearer session management docs
❌ Avoid: Too many unmaintained strategies
```

#### 3.1.5 Feature Logic Analysis

**Purpose**: Understand how features actually work

**What to Analyze**:

**1. User Flows**
```
For each major feature:
- Map the complete user journey
- Identify all steps and decision points
- Note error handling at each step
- Document edge cases
- Understand state transitions
```

**Example: Password Reset Flow**
```
Auth0 Flow:
1. User clicks "Forgot Password"
2. System shows email input
3. User enters email
4. System validates email format
5. System checks if email exists
   - If not: Shows generic "check email" message (security)
   - If yes: Sends reset email
6. User receives email (within 60 seconds)
7. User clicks reset link
8. System validates token
   - If expired: Shows error, offers resend
   - If invalid: Shows error, redirects to forgot password
   - If valid: Shows password reset form
9. User enters new password
10. System validates password strength
11. System updates password
12. System invalidates old sessions
13. System logs user in automatically
14. System sends confirmation email

Edge Cases Handled:
- Email in spam folder (clear instructions)
- Multiple reset requests (only latest valid)
- Token expiration (24 hours)
- Password reuse prevention
- Rate limiting (max 5 requests/hour)
- Account lockout after suspicious activity
```

**2. Data Models**
```
Reverse engineer:
- What data is stored?
- How is it structured?
- What are the relationships?
- What are the constraints?
- How is it validated?
```

**3. Business Logic**
```
Understand:
- Validation rules
- Business rules
- Calculation logic
- State machines
- Workflow orchestration
```

**4. Error Handling**
```
Document:
- What errors can occur?
- How are they handled?
- What messages are shown?
- How is recovery handled?
- What is logged?
```

**5. Security Measures**
```
Identify:
- Authentication mechanisms
- Authorization checks
- Input validation
- Output encoding
- Rate limiting
- Audit logging
```

#### 3.1.6 Market Expectations

**Understand User Expectations**:

**1. Table Stakes Features**
```
Features users expect as standard:
- Email/password authentication
- Password reset
- Secure password storage
- Session management
- HTTPS enforcement
```

**2. Competitive Features**
```
Features that differentiate:
- Social login
- Two-factor authentication
- Biometric authentication
- Single sign-on
- Passwordless login
```

**3. Emerging Trends**
```
New expectations forming:
- Passkeys (WebAuthn)
- Decentralized identity
- Privacy-first authentication
- Zero-knowledge proofs
```

**4. User Experience Standards**
```
UX expectations:
- One-click social login
- Password managers integration
- Clear error messages
- Mobile-friendly
- Accessibility compliant
```

### 3.2 Technical Research

**Research Areas**:

**1. Existing Solutions**
- What solutions already exist?
- What are their strengths and weaknesses?
- What can we learn from them?
- What should we avoid?

**2. Technology Options**
- What technologies are available?
- What are the trade-offs?
- What is the learning curve?
- What is the community support?

**3. Integration Points**
- What systems must we integrate with?
- What APIs are available?
- What are the integration constraints?
- What are the data formats?

**4. Security and Compliance**
- What security standards apply?
- What compliance requirements exist?
- What are the audit requirements?
- What are the data protection needs?

**Example Research**:
```
Technical Research: Authentication

Existing Solutions:
- Auth0: Full-featured, expensive, easy integration
- Firebase Auth: Good for mobile, limited customization
- Passport.js: Flexible, requires more setup
- Custom: Full control, more maintenance

Technology Options:
- JWT tokens: Stateless, scalable, no server-side sessions
- Session cookies: Stateful, simpler, requires session store
- OAuth 2.0: Industry standard, complex to implement

Security Standards:
- OWASP Top 10 (authentication vulnerabilities)
- NIST password guidelines
- bcrypt for password hashing (cost factor 12+)
- HTTPS required for all auth endpoints

Compliance:
- GDPR: User consent, data portability, right to deletion
- CCPA: Privacy policy, opt-out mechanisms
- SOC 2: Audit logs, access controls
```

### 3.2 Constraint Analysis

**Identify Constraints**:

**1. Technical Constraints**
- Platform limitations
- Technology stack restrictions
- Performance requirements
- Scalability needs
- Integration requirements

**2. Business Constraints**
- Budget limitations
- Timeline requirements
- Resource availability
- Market expectations
- Competitive pressure

**3. Regulatory Constraints**
- Legal requirements
- Industry standards
- Compliance mandates
- Data protection laws
- Accessibility requirements

**4. User Constraints**
- User technical literacy
- Device capabilities
- Network conditions
- Accessibility needs
- Cultural considerations

**Example**:
```
Constraints: Authentication System

Technical:
- Must work on web and mobile
- Must support 10,000 concurrent users
- Must respond within 200ms
- Must integrate with existing user database

Business:
- Budget: $50,000 for implementation
- Timeline: 3 months to launch
- Team: 2 backend, 1 frontend developer
- Must not disrupt existing users

Regulatory:
- GDPR compliance required (EU users)
- CCPA compliance required (CA users)
- Must provide privacy policy
- Must allow data export/deletion

User:
- 60% mobile users
- 40% users over 50 years old
- 20% users with accessibility needs
- Global user base (multiple languages)
```


### 3.3 Risk Analysis

**Identify Risks**:

**1. Technical Risks**
- Technology may not scale
- Integration may be complex
- Performance may be inadequate
- Security vulnerabilities

**2. Business Risks**
- Budget overruns
- Timeline delays
- Resource unavailability
- Market changes

**3. User Risks**
- Poor user adoption
- Usability issues
- Accessibility problems
- Cultural misunderstandings

**Risk Assessment Matrix**:

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Password reset emails go to spam | High | High | Use reputable email service, implement SPF/DKIM |
| Users forget passwords frequently | High | Medium | Implement social login, password managers |
| Security breach | Low | Critical | Follow OWASP guidelines, regular audits |
| Poor mobile experience | Medium | High | Mobile-first design, responsive UI |

## Step 4: Synthesize Findings

### 4.1 Create Discovery Document

**Document Structure**:

```markdown
# Discovery Document: [Feature Name]

## Executive Summary
- Problem statement
- Proposed solution
- Key findings
- Recommendations

## Problem Space
- Current situation
- Pain points
- Stakeholder needs
- Success criteria

## Research Findings
- Domain analysis
- Technical research
- Competitive analysis
- User research

## Constraints
- Technical constraints
- Business constraints
- Regulatory constraints
- User constraints

## Risks
- Identified risks
- Risk assessment
- Mitigation strategies

## Recommendations
- Proposed approach
- Technology choices
- Implementation strategy
- Next steps

## Appendices
- Interview notes
- Research references
- Diagrams and mockups
```

### 4.2 Prioritize Requirements

**MoSCoW Method**:

**Must Have (M)**:
- Critical for launch
- Legal/regulatory requirements
- Core functionality
- Without these, solution fails

**Should Have (S)**:
- Important but not critical
- Significant value
- Can be delayed if needed
- Workarounds exist

**Could Have (C)**:
- Nice to have
- Small value add
- Easy to implement
- Low priority

**Won't Have (W)**:
- Out of scope
- Future consideration
- Not valuable enough
- Too complex/expensive

**Example**:
```
Authentication Feature Prioritization

Must Have:
- Email + password authentication
- Secure password storage (bcrypt)
- Password reset via email
- Session management
- HTTPS enforcement
- GDPR compliance

Should Have:
- Social login (Google, Facebook)
- Two-factor authentication
- Remember me functionality
- Account lockout after failed attempts
- Password strength requirements

Could Have:
- Biometric authentication
- Passwordless login (magic links)
- Single sign-on with partners
- Login history tracking

Won't Have (this release):
- Hardware token support
- Certificate-based authentication
- LDAP integration
- Custom OAuth provider
```


## Step 5: Transform to Requirements

### 5.1 From Findings to User Stories

**Transformation Process**:

**Finding** → **User Story** → **Acceptance Criteria**

**Example 1**:
```
Finding: Users forget passwords frequently (from support tickets)

User Story:
As a user who forgot my password,
I want to reset it via email,
So that I can regain access to my account

Acceptance Criteria:
1. WHEN a User clicks "Forgot Password", THE System SHALL display email input form
2. WHEN a User submits valid email, THE System SHALL send reset link within 60 seconds
3. THE System SHALL expire reset links after 24 hours
4. WHEN a User clicks valid reset link, THE System SHALL display password reset form
5. WHEN a User submits new password, THE System SHALL update password and log user in
```

**Example 2**:
```
Finding: Security requirement for password storage (from compliance research)

User Story:
As a security officer,
I want user passwords securely hashed,
So that user data is protected from breaches

Acceptance Criteria:
1. THE System SHALL hash passwords using bcrypt with cost factor 12 or higher
2. THE System SHALL never store passwords in plain text
3. THE System SHALL never log passwords in any form
4. THE System SHALL use unique salt for each password
5. WHEN password is verified, THE System SHALL use constant-time comparison
```

### 5.2 Create Requirements Glossary

**Purpose**: Define all domain terms used in requirements

**Format**:
```markdown
## Glossary

- **Authentication**: Process of verifying user identity
- **Authorization**: Process of determining user permissions
- **Session**: Server-side storage of user state
- **Token**: Client-side credential for authentication
- **JWT**: JSON Web Token, a token format
- **bcrypt**: Password hashing algorithm
- **Salt**: Random data added to password before hashing
- **Two-Factor Authentication (2FA)**: Additional verification step
- **OAuth**: Open standard for authorization
- **SSO**: Single Sign-On, one login for multiple systems
```

### 5.3 Validate Requirements

**Validation Checklist**:

**Completeness**:
- [ ] All stakeholder needs addressed?
- [ ] All constraints documented?
- [ ] All risks mitigated?
- [ ] All edge cases considered?

**Consistency**:
- [ ] No contradictions between requirements?
- [ ] Terminology used consistently?
- [ ] Priorities aligned?
- [ ] Dependencies clear?

**Feasibility**:
- [ ] Technically achievable?
- [ ] Within budget?
- [ ] Within timeline?
- [ ] Resources available?

**Testability**:
- [ ] Can each requirement be tested?
- [ ] Success criteria measurable?
- [ ] Acceptance criteria clear?
- [ ] Test scenarios identifiable?

**Traceability**:
- [ ] Each requirement traces to business need?
- [ ] Each requirement has unique ID?
- [ ] Dependencies documented?
- [ ] Source documented?

## Discovery Checklist

### Before Writing Requirements

- [ ] **Problem Space Understood**
  - [ ] Core problem defined
  - [ ] Stakeholders identified
  - [ ] Domain analyzed
  - [ ] Vocabulary documented

- [ ] **Research Completed**
  - [ ] Stakeholder interviews conducted
  - [ ] Documents analyzed
  - [ ] Users observed
  - [ ] **Competitive analysis performed**
    - [ ] Direct competitors identified and analyzed
    - [ ] Indirect competitors studied
    - [ ] Open-source alternatives investigated
    - [ ] Feature comparison matrix created
    - [ ] User reviews analyzed
    - [ ] Feature logic reverse-engineered
    - [ ] Market expectations documented
  - [ ] Technical options researched

- [ ] **Constraints Identified**
  - [ ] Technical constraints documented
  - [ ] Business constraints documented
  - [ ] Regulatory constraints documented
  - [ ] User constraints documented

- [ ] **Risks Assessed**
  - [ ] Risks identified
  - [ ] Risks prioritized
  - [ ] Mitigation strategies defined

- [ ] **Findings Synthesized**
  - [ ] Discovery document created
  - [ ] Requirements prioritized (MoSCoW)
  - [ ] Recommendations documented

- [ ] **Ready for Requirements**
  - [ ] Stakeholders aligned
  - [ ] Scope agreed upon
  - [ ] Success criteria defined
  - [ ] Glossary created


## Common Pitfalls

### 1. Jumping to Solutions

**Problem**: Defining solutions instead of problems

**Example**:
- ❌ "We need a React login form"
- ✅ "Users need to securely access their accounts"

**Fix**: Focus on the problem and user needs, not implementation

### 2. Assuming Knowledge

**Problem**: Assuming everyone understands domain terms

**Example**:
- ❌ "Implement OAuth flow"
- ✅ "Implement OAuth 2.0 authorization flow (see Glossary)"

**Fix**: Define all terms in glossary, explain concepts

### 3. Skipping Stakeholders

**Problem**: Not involving all affected parties

**Example**:
- Missing legal team → compliance issues discovered late
- Missing support team → unusable password reset flow

**Fix**: Map all stakeholders early, involve them throughout

### 4. Insufficient Research

**Problem**: Writing requirements without understanding domain

**Example**:
- Inventing custom authentication instead of using standards
- Missing regulatory requirements (GDPR, CCPA)

**Fix**: Research thoroughly before writing requirements

### 5. Vague Requirements

**Problem**: Requirements that can't be tested or measured

**Example**:
- ❌ "System should be secure"
- ✅ "THE System SHALL hash passwords using bcrypt with cost factor 12"

**Fix**: Use EARS patterns, make requirements specific and measurable

## Templates

### Competitive Analysis Template

```markdown
# Competitive Analysis: [Feature Name]

**Date**: [YYYY-MM-DD]
**Analyst**: [Name]
**Feature**: [Feature being analyzed]

## Executive Summary

### Key Findings
1. [Finding 1]
2. [Finding 2]
3. [Finding 3]

### Recommendations
- [Recommendation 1]
- [Recommendation 2]

---

## Competitor Landscape

### Direct Competitors
| Competitor | Market Share | Strengths | Weaknesses | Price |
|------------|--------------|-----------|------------|-------|
| [Name] | [%] | [Strengths] | [Weaknesses] | [$] |

### Indirect Competitors
| Competitor | Approach | Relevance | Notes |
|------------|----------|-----------|-------|
| [Name] | [Approach] | [H/M/L] | [Notes] |

### Open-Source Alternatives
| Project | Stars | Active | License | Maturity |
|---------|-------|--------|---------|----------|
| [Name] | [#] | [Y/N] | [License] | [H/M/L] |

---

## Feature Comparison Matrix

| Feature | Comp A | Comp B | Comp C | Open-Source | Our Req |
|---------|--------|--------|--------|-------------|---------|
| [Feature 1] | ✅ | ✅ | ❌ | ✅ | Must |
| [Feature 2] | ✅ | ❌ | ✅ | ❌ | Should |
| [Feature 3] | ❌ | ✅ | ✅ | ✅ | Could |

**Legend**: ✅ Supported | ❌ Not Supported | ⚠️ Partial | 🔄 Planned

---

## Deep Dive: [Competitor Name]

### Overview
- **Company**: [Company name]
- **Product**: [Product name]
- **Target Market**: [Market]
- **Pricing**: [Pricing model]
- **Users**: [Estimated users]

### Strengths
1. [Strength 1]
   - Evidence: [Link/source]
   - Impact: [Why it matters]

2. [Strength 2]
   - Evidence: [Link/source]
   - Impact: [Why it matters]

### Weaknesses
1. [Weakness 1]
   - Evidence: [Link/source]
   - Opportunity: [How we can do better]

2. [Weakness 2]
   - Evidence: [Link/source]
   - Opportunity: [How we can do better]

### User Experience
- **Onboarding**: [Rating 1-5] - [Notes]
- **Interface**: [Rating 1-5] - [Notes]
- **Documentation**: [Rating 1-5] - [Notes]
- **Support**: [Rating 1-5] - [Notes]

### Technical Implementation
- **Architecture**: [Description]
- **Technologies**: [Tech stack]
- **Performance**: [Metrics]
- **Security**: [Approach]

### User Feedback
**Positive Reviews**:
- "[Quote from review]" - [Source]
- "[Quote from review]" - [Source]

**Negative Reviews**:
- "[Quote from review]" - [Source]
- "[Quote from review]" - [Source]

### Lessons Learned
✅ **Adopt**: [What to copy]
✅ **Learn From**: [What to learn from]
✅ **Improve On**: [What to do better]
❌ **Avoid**: [What not to do]

### Their Competitive Edges
1. **[Edge 1]**
   - What they have: [Capability]
   - Why powerful: [Impact]
   - Our response: [Strategy to overcome]
   - Requirements: [What this means for us]

2. **[Edge 2]**
   - What they have: [Capability]
   - Why powerful: [Impact]
   - Our response: [Strategy to overcome]
   - Requirements: [What this means for us]

---

## Open-Source Analysis: [Project Name]

### Project Details
- **Repository**: [URL]
- **Stars**: [#] | **Forks**: [#]
- **Contributors**: [#]
- **Last Commit**: [Date]
- **License**: [License type]
- **Language**: [Primary language]

### Quality Assessment
- **Popularity**: ⭐⭐⭐⭐⭐ (5/5)
- **Activity**: ⭐⭐⭐⭐☆ (4/5)
- **Documentation**: ⭐⭐⭐☆☆ (3/5)
- **Test Coverage**: [%]
- **Community Health**: [Score]

### Code Analysis
**Architecture Patterns**:
- [Pattern 1]: [Description]
- [Pattern 2]: [Description]

**Notable Implementations**:
- [Feature]: [How it's implemented]
- [Feature]: [How it's implemented]

**Edge Cases Handled**:
- [Edge case 1]: [How handled]
- [Edge case 2]: [How handled]

### Issue Analysis
**Common Problems** (from GitHub issues):
1. [Problem 1] - [# of issues]
   - Root cause: [Analysis]
   - Our approach: [How we'll avoid]

2. [Problem 2] - [# of issues]
   - Root cause: [Analysis]
   - Our approach: [How we'll avoid]

**Feature Requests** (unmet needs):
1. [Request 1] - [# of requests]
   - Opportunity: [How we can address]

2. [Request 2] - [# of requests]
   - Opportunity: [How we can address]

### Code Snippets Worth Studying
```[language]
// [Description of what this code does well]
[Code snippet]
```

---

## Feature Logic Analysis

### User Flow: [Feature Name]

**Happy Path**:
```
1. [Step 1]
2. [Step 2]
3. [Step 3]
...
```

**Error Paths**:
```
Error 1: [Condition]
- Handling: [How handled]
- User feedback: [What user sees]
- Recovery: [How to recover]

Error 2: [Condition]
- Handling: [How handled]
- User feedback: [What user sees]
- Recovery: [How to recover]
```

**Edge Cases**:
```
1. [Edge case]: [How handled]
2. [Edge case]: [How handled]
```

### Data Model
```
[Entity]:
- Field 1: [Type] - [Constraints]
- Field 2: [Type] - [Constraints]
- Relationships: [Description]
```

### Business Rules
1. [Rule 1]: [Description]
2. [Rule 2]: [Description]

### Security Measures
- [Measure 1]: [Implementation]
- [Measure 2]: [Implementation]

---

## Market Expectations

### Table Stakes (Must Have)
- [Feature 1]: Expected by 100% of users
- [Feature 2]: Expected by 100% of users

### Competitive (Should Have)
- [Feature 1]: Offered by 80% of competitors
- [Feature 2]: Offered by 60% of competitors

### Differentiators (Could Have)
- [Feature 1]: Offered by 20% of competitors
- [Feature 2]: Emerging trend

### UX Standards
- [Standard 1]: [Description]
- [Standard 2]: [Description]

---

## Competitive Advantage Analysis

### Their Edges Over Us

| Competitor | Advantage | Why It Matters | Our Response Strategy |
|------------|-----------|----------------|----------------------|
| [Comp A] | [Advantage 1] | [Impact] | [How we'll overcome] |
| [Comp A] | [Advantage 2] | [Impact] | [How we'll overcome] |
| [Comp B] | [Advantage 1] | [Impact] | [How we'll overcome] |

**Detailed Analysis**:

#### Competitor A: [Name]

**Edge 1: [Specific Advantage]**
- **What they have**: [Description]
- **Why it's powerful**: [Impact on users/market]
- **Evidence**: [Metrics, reviews, market data]
- **Our gap**: [What we're missing]
- **Overcome strategy**:
  - Option 1: [Match it] - [How and timeline]
  - Option 2: [Work around it] - [Alternative approach]
  - Option 3: [Accept it] - [Why it's okay to not have]
- **Decision**: [Chosen strategy]
- **Requirements impact**: [What requirements this creates]

**Edge 2: [Specific Advantage]**
- **What they have**: [Description]
- **Why it's powerful**: [Impact]
- **Evidence**: [Source]
- **Our gap**: [What we're missing]
- **Overcome strategy**:
  - [Strategy with timeline]
- **Decision**: [Chosen approach]
- **Requirements impact**: [New requirements]

#### Competitor B: [Name]

**Edge 1: [Specific Advantage]**
- [Same structure as above]

### Our Edges Over Them

| Our Advantage | Competitors Lacking | Value to Users | How to Leverage |
|---------------|---------------------|----------------|-----------------|
| [Advantage 1] | [Who lacks it] | [User benefit] | [Strategy] |
| [Advantage 2] | [Who lacks it] | [User benefit] | [Strategy] |

**Detailed Analysis**:

#### Our Edge 1: [Specific Advantage]

**What we have/will have**:
- [Description of our capability]
- [Why we can do this]
- [Technical/business reason for advantage]

**Who lacks it**:
- Competitor A: [Why they don't have it]
- Competitor B: [Why they don't have it]
- Competitor C: [Why they don't have it]

**Value to users**:
- Primary benefit: [Main value]
- Secondary benefits: [Additional value]
- Target users: [Who cares most]
- Quantified impact: [Metrics if possible]

**Evidence of demand**:
- User requests: [From competitor reviews/forums]
- Market research: [Data]
- Industry trends: [Trends supporting this]

**How to leverage**:
- Marketing message: [How to communicate]
- Feature priority: [Must/Should/Could]
- Requirements: [Specific requirements to capture this]

**Sustainability**:
- Can competitors copy?: [Yes/No and timeline]
- Our moat: [Why we can maintain advantage]
- Evolution plan: [How to stay ahead]

#### Our Edge 2: [Specific Advantage]

**What we have/will have**:
- [Description]

**Who lacks it**:
- [Analysis]

**Value to users**:
- [Benefits]

**How to leverage**:
- [Strategy]

### Competitive Positioning Matrix

```
                High Complexity
                      |
    Comp A ●          |          
                      |
    Comp B ●          |     ● Us (Target)
                      |
Low Cost ----------------------------- High Cost
                      |
              ● Comp C|
                      |
                Low Complexity
```

**Our Position**:
- **Target**: [Where we want to be]
- **Differentiation**: [How we're different]
- **Rationale**: [Why this position]

### Feature Differentiation Strategy

#### Must Match (Parity Features)

| Feature | Competitors Have | Why We Must Match | Timeline |
|---------|------------------|-------------------|----------|
| [Feature 1] | All | Table stakes | MVP |
| [Feature 2] | 80% | Market expectation | MVP |

**Rationale**: Without these, we can't compete

#### Should Differentiate (Competitive Features)

| Feature | Who Has It | Our Approach | Advantage |
|---------|------------|--------------|-----------|
| [Feature 1] | Comp A, B | [Our twist] | [Benefit] |
| [Feature 2] | Comp A | [Better version] | [Benefit] |

**Rationale**: These create competitive advantage

#### Must Innovate (Unique Features)

| Feature | No One Has | User Need | Our Solution |
|---------|------------|-----------|--------------|
| [Feature 1] | None | [Unmet need] | [Innovation] |
| [Feature 2] | None | [Pain point] | [Innovation] |

**Rationale**: These are our differentiators

### Gap Analysis

### What Competitors Do Well (Learn From)
1. [Capability 1]
   - Who does it: [Competitors]
   - Why it matters: [Impact]
   - Our approach: [How we'll match/exceed]
   - Requirements: [What to add]

### What Competitors Miss (Opportunity)
1. [Gap 1]
   - Evidence: [User complaints, missing features]
   - Opportunity: [How we can fill]
   - Value: [Potential impact]
   - Our solution: [How we'll address]
   - Requirements: [What to add]

### What We'll Do Better (Differentiation)
1. [Differentiator 1]
   - Competitor approach: [How they do it]
   - Our approach: [How we'll do it better]
   - Why better: [Specific improvements]
   - Evidence: [User demand, market data]
   - Requirements: [What to add]

---

## Recommendations

### Must Adopt
1. [Practice/Feature 1]
   - Reason: [Why]
   - Source: [Who does this well]

### Should Consider
1. [Practice/Feature 1]
   - Reason: [Why]
   - Trade-offs: [Considerations]

### Should Avoid
1. [Practice/Feature 1]
   - Reason: [Why]
   - Evidence: [What went wrong]

### Innovation Opportunities
1. [Opportunity 1]
   - Gap: [What's missing]
   - Approach: [How to address]
   - Risk: [Considerations]

---

## Example: Complete Competitive Advantage Analysis

### Feature: User Authentication System

#### Their Edges Over Us

**Auth0's Edges**:

**Edge 1: Instant Setup (< 1 hour)**
- **What they have**: Pre-built UI components, SDKs for all platforms, one-click integrations
- **Why it's powerful**: Developers can launch in hours vs. weeks
- **Evidence**: 
  - "Setup took 30 minutes" - 500+ reviews
  - Market leader with 10M+ developers
  - 99.99% uptime SLA
- **Our gap**: We need 2-3 weeks to build custom solution
- **Overcome strategy**:
  - Option 1: Match it - Create pre-built components (4 weeks dev time)
  - Option 2: Work around - Provide excellent docs + templates (1 week)
  - Option 3: Accept - Target users who need customization anyway
- **Decision**: Option 2 + 3 - Focus on customization as strength
- **Requirements impact**:
  - Must: Comprehensive documentation
  - Must: Code templates for common frameworks
  - Should: CLI tool for quick setup

**Edge 2: Enterprise Features (SSO, SAML, LDAP)**
- **What they have**: Full enterprise identity integration
- **Why it's powerful**: Required for enterprise sales
- **Evidence**: 50% of enterprise deals require SSO
- **Our gap**: No enterprise features in MVP
- **Overcome strategy**:
  - Option 1: Build for v2.0 (6 months)
  - Option 2: Partner with enterprise auth provider
  - Option 3: Target SMB market first
- **Decision**: Option 3 - Explicitly target SMB/startups
- **Requirements impact**:
  - Won't Have (v1.0): SSO, SAML, LDAP
  - Must (v2.0): Enterprise features roadmap

**Firebase's Edge: Mobile-First Experience**
- **What they have**: Native mobile SDKs, offline support, real-time sync
- **Why it's powerful**: Best mobile developer experience
- **Evidence**: #1 choice for mobile apps (40% market share)
- **Our gap**: Web-first approach
- **Overcome strategy**:
  - Option 1: Build mobile SDKs (8 weeks)
  - Option 2: Focus on web + mobile web
  - Option 3: Partner with mobile auth library
- **Decision**: Option 2 - Excellent mobile web experience
- **Requirements impact**:
  - Must: Mobile-responsive UI
  - Must: Progressive Web App support
  - Should: React Native compatibility

#### Our Edges Over Them

**Edge 1: Full Self-Hosting + Customization**

**What we have/will have**:
- Complete source code access
- Self-hosted deployment option
- Full UI customization
- No vendor lock-in
- Data sovereignty

**Who lacks it**:
- Auth0: Cloud-only, limited customization
- Firebase: Cloud-only, Google ecosystem lock-in
- Okta: Cloud-only, expensive

**Value to users**:
- Primary: Data stays in their infrastructure (compliance)
- Secondary: No per-user pricing (cost savings at scale)
- Target users: Regulated industries, privacy-conscious, cost-sensitive
- Quantified impact: Save $50k/year at 10k users vs. Auth0

**Evidence of demand**:
- "Need self-hosted auth" - 200+ GitHub issues on Auth0 alternatives
- GDPR/HIPAA requirements driving self-hosting
- 30% of developers prefer self-hosted (Stack Overflow survey)

**How to leverage**:
- Marketing: "Your auth, your infrastructure, your control"
- Feature priority: Must Have (MVP)
- Requirements:
  - Must: Docker deployment
  - Must: Kubernetes support
  - Must: Complete documentation for self-hosting
  - Should: One-click cloud deployment option

**Sustainability**:
- Can competitors copy?: Auth0 unlikely (business model conflict)
- Our moat: Open-source community, self-hosting expertise
- Evolution: Add managed hosting option for revenue

**Edge 2: Transparent, Predictable Pricing**

**What we have/will have**:
- Open-source (free)
- Optional managed hosting (flat rate)
- No per-user fees
- No surprise costs

**Who lacks it**:
- Auth0: Complex pricing, expensive at scale
- Okta: Enterprise pricing (opaque)
- Firebase: Usage-based (unpredictable)

**Value to users**:
- Primary: Predictable costs (budget planning)
- Secondary: No penalty for growth
- Target: Startups, scale-ups, cost-conscious enterprises
- Quantified: 10x cheaper at 100k users

**Evidence of demand**:
- "Auth0 pricing killed us" - common complaint
- #1 reason for switching from Auth0 (per reviews)
- Pricing transparency = #2 buying factor (Gartner)

**How to leverage**:
- Marketing: "Authentication that doesn't punish success"
- Pricing page: Show cost comparison calculator
- Requirements:
  - Must: No per-user limits in self-hosted
  - Should: Flat-rate managed option
  - Must: Public, transparent pricing

**Sustainability**:
- Can competitors copy?: Unlikely (revenue model)
- Our moat: Open-source + optional services model
- Evolution: Add premium support, consulting

**Edge 3: Developer-First Experience**

**What we have/will have**:
- Built by developers, for developers
- Excellent documentation
- Active community support
- Rapid iteration based on feedback
- Open roadmap

**Who lacks it**:
- Auth0: Corporate, slower iteration
- Okta: Enterprise-focused, complex
- Firebase: Google ecosystem, limited flexibility

**Value to users**:
- Primary: Faster problem resolution
- Secondary: Influence product direction
- Target: Developer-led organizations
- Quantified: 50% faster issue resolution

**Evidence of demand**:
- Developer experience = #1 tool selection factor
- "Auth0 support is slow" - common complaint
- Community-driven projects growing faster

**How to leverage**:
- Marketing: "Built with developers, not just for them"
- Community: Active Discord, GitHub discussions
- Requirements:
  - Must: Comprehensive docs with examples
  - Must: Active community channels
  - Should: Public roadmap
  - Should: Contribution guidelines

**Sustainability**:
- Can competitors copy?: Hard to change culture
- Our moat: Community, open-source ethos
- Evolution: Developer advocacy program

### Competitive Positioning

```
                High Customization
                      |
                      |     ● Us
                      |
    Keycloak ●        |
                      |
Low Cost ----------------------------- High Cost
                      |
                      |          ● Auth0
                      |
              ● Firebase
                      |
                Low Customization
```

**Our Position**: High customization, moderate cost
**Differentiation**: Self-hosted + customizable + affordable
**Rationale**: Underserved market between DIY and expensive SaaS

### Feature Strategy

**Must Match (Parity)**:
- Email/password auth - All competitors have it - MVP
- Password reset - All competitors have it - MVP
- Social login - 90% have it - MVP
- 2FA - 80% have it - v1.1

**Should Differentiate**:
- Self-hosting - Only Keycloak has it - Our version easier - MVP
- Customization - Limited in competitors - Full control - MVP
- Pricing - Transparent vs. complex - Clear advantage - MVP

**Must Innovate**:
- Developer experience - Better docs, faster support - MVP
- Privacy-first - No tracking, full data control - MVP
- Community-driven - Public roadmap, open governance - MVP

### Requirements Impact

**From Competitive Analysis**:

**Must Have (to compete)**:
- Email/password authentication
- Password reset via email
- Social login (Google, GitHub)
- Self-hosting support (Docker, K8s)
- Comprehensive documentation
- Transparent pricing

**Should Have (to differentiate)**:
- Full UI customization
- No per-user limits
- Active community support
- Public roadmap
- Privacy-first defaults

**Could Have (to innovate)**:
- Developer CLI tool
- Migration tools from Auth0/Firebase
- Cost comparison calculator
- Community plugins system

**Won't Have (v1.0)**:
- Enterprise SSO/SAML
- LDAP integration
- Hardware token support
- (Target SMB first, enterprise later)

---

## References

### Competitor Websites
- [Competitor 1]: [URL]
- [Competitor 2]: [URL]

### Open-Source Repositories
- [Project 1]: [GitHub URL]
- [Project 2]: [GitHub URL]

### User Reviews
- [Review site 1]: [URL]
- [Review site 2]: [URL]

### Technical Documentation
- [Doc 1]: [URL]
- [Doc 2]: [URL]

### Industry Reports
- [Report 1]: [URL]
- [Report 2]: [URL]
```

---

### Discovery Document Template

```markdown
# Discovery Document: [Feature Name]

**Date**: [YYYY-MM-DD]
**Author**: [Name]
**Stakeholders**: [List]

## Executive Summary

### Problem Statement
[What problem are we solving?]

### Proposed Solution
[High-level solution approach]

### Key Findings
1. [Finding 1]
2. [Finding 2]
3. [Finding 3]

### Recommendations
[What should we do?]

---

## Problem Space Analysis

### Current Situation
[How things work today]

### Pain Points
1. [Pain point 1]
2. [Pain point 2]

### Stakeholder Needs
| Stakeholder | Need | Priority |
|-------------|------|----------|
| [Role] | [Need] | [H/M/L] |

### Success Criteria
- [Criterion 1]
- [Criterion 2]

---

## Research Findings

### Domain Analysis
- Industry: [Industry name]
- Standards: [Relevant standards]
- Regulations: [Applicable regulations]
- Common Patterns: [Typical approaches]

### Technical Research
- Existing Solutions: [What exists]
- Technology Options: [Available technologies]
- Integration Points: [Systems to integrate]
- Security Requirements: [Security needs]

### Competitive Analysis
| Competitor | Approach | Strengths | Weaknesses |
|------------|----------|-----------|------------|
| [Name] | [Approach] | [Strengths] | [Weaknesses] |

### User Research
- User Observations: [What we saw]
- User Journeys: [Current journeys]
- Pain Points: [User frustrations]
- Opportunities: [Improvement areas]

---

## Constraints

### Technical Constraints
- [Constraint 1]
- [Constraint 2]

### Business Constraints
- Budget: [Amount]
- Timeline: [Duration]
- Resources: [Available resources]

### Regulatory Constraints
- [Regulation 1]
- [Regulation 2]

### User Constraints
- [Constraint 1]
- [Constraint 2]

---

## Risk Analysis

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| [Risk] | [H/M/L] | [H/M/L] | [Strategy] |

---

## Requirements Prioritization

### Must Have (M)
- [Requirement 1]
- [Requirement 2]

### Should Have (S)
- [Requirement 1]
- [Requirement 2]

### Could Have (C)
- [Requirement 1]
- [Requirement 2]

### Won't Have (W)
- [Requirement 1]
- [Requirement 2]

---

## Recommendations

### Proposed Approach
[Recommended solution]

### Technology Choices
[Recommended technologies]

### Implementation Strategy
[How to implement]

### Next Steps
1. [Step 1]
2. [Step 2]
3. [Step 3]

---

## Appendices

### Interview Notes
[Link to interview notes]

### Research References
1. [Reference 1]
2. [Reference 2]

### Diagrams
[Include or link to diagrams]
```

## Summary

Requirements discovery is a systematic process:

1. **Understand the Problem Space** (20% of time)
   - Define core problem
   - Identify stakeholders
   - Analyze domain

2. **Elicit Information** (30% of time)
   - Conduct interviews
   - Analyze documents
   - Observe users
   - Run workshops

3. **Research and Analyze** (30% of time)
   - Technical research
   - Constraint analysis
   - Risk assessment

4. **Synthesize Findings** (15% of time)
   - Create discovery document
   - Prioritize requirements
   - Validate findings

5. **Transform to Requirements** (5% of time)
   - Write user stories
   - Create acceptance criteria
   - Build glossary

**Key Principle**: Invest time in discovery to save time in implementation. Poor requirements lead to rework, delays, and failed projects.

**Rule of Thumb**: Spend 20-40% of total project time on discovery and requirements before writing any code.
