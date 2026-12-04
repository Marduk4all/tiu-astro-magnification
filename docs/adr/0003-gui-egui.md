# ADR-0003: GUI with egui/eframe

Status: accepted

egui/eframe (MIT/Apache) as in the sibling projects: shared header, theme and accessibility tests.
All calculations take microseconds, so the app recalculates on every frame; no worker thread.
