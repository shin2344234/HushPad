---
id: HP-71
title: '[LATER] F31: cache the Direct2D bitmap of each shown image'
status: Done
assignee: []
created_date: '2026-12-06T14:37:21Z'
updated_date: '2026-12-06T23:58:43Z'
labels: []
dependencies: []
ordinal: 71000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From HP-28. image::draw rebuilds the bitmap on every paint.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 image::draw builds the Direct2D bitmap once per picture and render target: a second paint with the same target reuses it (unit test compares the bitmap)
- [x] #2 The bitmap is rebuilt after the window's render target is recreated (unit test bumps the target epoch and sees a new bitmap)
- [x] #3 The cache lives in the Picture, so it drops with the note: no bitmap outlives the picture (unit test checks the COM refcount after drop)
- [x] #4 cargo build --release and cargo test pass with no new warnings
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance criteria all verified, not assumed
- [x] #2 Builds and runs without new warnings
- [x] #3 Tests added or updated for changed behavior
- [x] #4 No work outside the task's scope
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Add a gpu cache field to Picture (RefCell of key and ID2D1Bitmap). 2. image::draw looks up the cache by target pointer plus a thread-local epoch that paint.rs bumps whenever it creates or drops a target. 3. Unit tests for reuse, rebuild after epoch change, drop with picture.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Files: src/images.rs, src/editor/image.rs, src/editor/paint.rs

image::draw now keeps the ID2D1Bitmap in Picture::gpu, keyed by render target address plus a thread epoch that paint.rs bumps when it makes or drops a target. Test the_bitmap_is_built_once_per_target_and_drops_with_the_picture covers reuse, rebuild and drop. cargo test: 240 passed. Release build has no warnings. Memory: one GPU copy per shown picture, freed with the picture (the CPU pixels stay for rebuilds).
<!-- SECTION:NOTES:END -->
