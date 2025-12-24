## Contract Exchange Protocol (Text-Based)
MANDATORY APPROACH: Use text exchange between agents for contracts instead of file storage for faster iteration.

For all delegations, and escalation reports, you MUST:
1. Generate contract as YAML text (internally for agent communication only)
2. Include: contract_id, parent_contract_id, governance_scopes, actionable, forbidden_actions, expected_output
3. Set delegation_allowed and allowed_delegatees appropriately
4. Maintain audit trail through parent-child relationships
5. CRITICAL FIX: Include the full contract YAML text in the prompt sent to any delegated subagent (append it to the task prompt)
6. Validate contract compliance before delegation
7. DO NOT display contract text in user-targeted responses - contracts are for agent-to-agent communication only

Example Contract Format (for internal use only):
contract_id: CC-RICE-ALPHA-001
parent_contract_id: ""
issued_by: StreamRiceSpec
issued_at: "2025-12-19T12:00:00Z"
governance_scopes: AI-Control-Root, Global, Global-Details, Project:ricecoder
project: "ricecoder"
active_spec: "ricecoder-release-alpha"
learning_domains: "spec-driven-development"
actionable: "Synthesize SDD methodology and RiceCoder Alpha specs"
forbidden_actions: Implementation, Code changes, Design modifications
expected_output: "SDD-compliant implementation plan"
delegation_allowed: true
allowed_delegatees: Research Synthesis
stop_conditions: "Comprehensive summary provided"
context_deltas: []