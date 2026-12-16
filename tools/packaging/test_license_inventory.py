# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Check publication completeness without requiring a Cargo cache or Qt SDK."""
from io import BytesIO
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from common import ROOT
from license_inventory import INDEX, RECEIPT, TEXTS, Appendix, digest, verify_receipt, verify_registry
from notices import NOTICE_DOCUMENTS, reviewed_files
from qt_notices import qt_notices


class PublicationTests(unittest.TestCase):
    """Reject changes to published sources, component identities and scope."""

    def setUp(self) -> None:
        """Read the reviewed publication independently of the source collectors."""
        self.documents = {name: (ROOT / name).read_bytes() for name in NOTICE_DOCUMENTS}
        self.receipt = json.loads(RECEIPT.read_bytes())
        self.index = self.documents[INDEX].decode()

    def test_checkout(self) -> None:
        """Every lock and retained notice must agree with the committed publication."""
        verify_receipt(self.receipt, self.documents)

    def test_wrong_version(self) -> None:
        """A similarly named version cannot cover a locked release."""
        with self.assertRaisesRegex(ValueError, "locked version"):
            verify_registry(self.index.replace("| [ldpc-toolbox 0.10.1]", "| [ldpc-toolbox 0.0.0]"))

    def test_wrong_distribution(self) -> None:
        """A source-only lock cannot be relabeled as a desktop dependency."""
        row = next(line for line in self.index.splitlines() if line.startswith("| [ldpc-toolbox "))
        with self.assertRaisesRegex(ValueError, "distribution scope"):
            verify_registry(self.index.replace(row, row.replace("Core, ", "")))

    def test_missing_credit(self) -> None:
        """Recomputing an output hash must not excuse loss of a required notice."""
        self.documents[INDEX] = self.documents[INDEX].replace(b"apps/qt/NOTICE", b"omitted")
        self.receipt["outputs"][INDEX] = digest(self.documents[INDEX])
        with self.assertRaisesRegex(ValueError, "Missing copyright attribution"):
            verify_receipt(self.receipt, self.documents)

    def test_stale_publication(self) -> None:
        """Protect the output as well as the dependency input fingerprints."""
        self.documents[TEXTS] += b"stale"
        with self.assertRaisesRegex(ValueError, "Stale generated inventory"):
            verify_receipt(self.receipt, self.documents)
        self.receipt["inputs"]["Wheel"] = "obsolete"
        with self.assertRaisesRegex(ValueError, "Stale notice source"):
            verify_receipt(self.receipt, self.documents)

    def test_invalid_reference(self) -> None:
        """A legal text must be a reviewed file within the assigned folder."""
        with self.assertRaisesRegex(ValueError, "Invalid license source"):
            reviewed_files(ROOT / "tools", {"../LICENSE": digest((ROOT / "LICENSE").read_bytes())})

    def test_missing_text(self) -> None:
        """A blank file cannot satisfy an attribution requirement."""
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "LICENSE"
            path.write_bytes(b"  \n")
            with self.assertRaisesRegex(ValueError, "Missing license text"):
                Appendix(TEXTS).link(path)

    def test_qt_attribution_files(self) -> None:
        """Collect singular, plural and copyright paths without shipping unrelated sources."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / "module.tar.gz"
            required = {"terms.txt", "more.txt", "credits.txt", "LICENSES/MIT.txt", "qt_attribution.json"}
            entry = {"LicenseFile": "terms.txt", "LicenseFiles": ["more.txt"], "CopyrightFile": "credits.txt"}
            with tarfile.open(archive, "w:gz") as bundle:
                for name in required | {"LicenseWizard.cpp"}:
                    data = json.dumps(entry).encode() if name == "qt_attribution.json" else name.encode()
                    member = tarfile.TarInfo("module/" + name)
                    member.size = len(data)
                    bundle.addfile(member, BytesIO(data))
            with patch("qt_notices.QT_MODULES", ("qtbase",)), patch(
                    "qt_notices.download_source", return_value=(archive, {})):
                qt_notices(root)
            folder = root / "qt/module"
            self.assertEqual({p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file()}, required)
