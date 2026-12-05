#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Check discovery, Rust declaration syntax and the live type-definition inventory."""
from pathlib import Path
import subprocess
import tempfile
import unittest

from rust_domain_types import audit, declarations


class RustTypeDefinitions(unittest.TestCase):
    """Cover private, public, macro-generated and bridge type definitions."""

    def test_definitions_attach_to_the_correct_item(self) -> None:
        """Associate each Rustdoc summary with the declaration it actually documents."""
        source = '''
            //! Scope of the module.
            /* struct Hidden; /* enum AlsoHidden {} */ */
            const TEXT: &str = r#"type Quoted = u8;"#;
            /// Counts sequence elements received after decoding.
            #[derive(Clone)]
            pub(in crate::scope) struct Count(u64);
            pub enum Undocumented {}
            #[doc = $meaning] pub type $name = u64;
            /// Physical units sent over the foreign connection.
            type Wire = ffi::Units;
            #[doc(hidden)] type Hidden = usize;
            #[doc = "   "] type Blank = u8;
            /// Documents the function.
            fn test() { type Inner = u8; }
        '''
        self.assertEqual([(name, ok) for _, name, ok in declarations(source)], [
            ('Count', True), ('Undocumented', False), ('name', True),
            ('Wire', True), ('Hidden', False), ('Blank', False), ('Inner', False),
        ])

    def test_discovery_includes_new_first_party_source_only(self) -> None:
        """Audit new first-party sources while excluding ignored and vendored artifacts."""
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            subprocess.run(['git', 'init', '--quiet', folder], check=True)
            (root / '.gitignore').write_text('target/\n')
            for path in ('src/model.rs', 'tools/new.rs', 'third-party/pinned.rs', 'target/gen.rs'):
                file = root / path
                file.parent.mkdir(exist_ok=True)
                file.write_text('type Missing = u64;\n')
            subprocess.run(['git', 'add', 'src/model.rs'], cwd=root, check=True)
            files, count, errors = audit(root)
            self.assertEqual((files, count), (2, 2))
            self.assertEqual([Path(e.split(':')[0]).as_posix() for e in errors],
                             ['src/model.rs', 'tools/new.rs'])

    def test_all_repository_definitions_have_a_summary(self) -> None:
        """Check all authored Rust declarations for a one-line domain definition."""
        files, count, errors = audit()
        self.assertGreater(files, 0)
        self.assertGreater(count, 0)
        self.assertEqual(errors, [])
