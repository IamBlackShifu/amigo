# ADR 0007: Afrofuturist visual identity

- Status: accepted
- Date: 1 December 2026

## Context

AMIGO needs an identity that is recognisably its own rather than a generic desktop-assistant shell. The product language already centres local agency, memory and an African operating context, so the interface should express those ideas without compromising accessibility or security semantics.

## Decision

Use a restrained Afrofuturist system across the desktop shell:

- an orbital `A` mark drawn as repository-owned SVG/React geometry;
- indigo-black foundations with solar gold, electric cyan and restrained magenta accents;
- angular panels, woven-grid structure and constellation/orbit details;
- Agency FB for display text on supported Windows systems and Bahnschrift for interface text, with local system fallbacks on other platforms;
- motion kept optional and decorative treatments kept behind readable content and visible focus states.

The same mark is the in-app brand asset and the source for generated native PNG/ICO icons. Brand colour does not replace warning, failure, approval or provider-state labels; those states retain text and structural indicators.

## Consequences

The shell has a distinctive visual voice without bundling proprietary font files or depending on remote assets. Rendering will vary slightly where the preferred local fonts are unavailable, so Linux typography and packaging remain release-verification items. Any future screen should reuse these tokens and motifs rather than introduce an unrelated visual system.
