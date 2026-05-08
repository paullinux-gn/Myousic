// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use glib_build_tools::compile_resources;

fn main() {
    compile_resources(&["data"], "data/icons.gresource.xml", "icons.gresource");
}
