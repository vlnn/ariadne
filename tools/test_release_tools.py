import pytest

import check_release
import release_notes

AGREEING = {"rust/Cargo.toml": "0.11.1", "rust/Cargo.lock": "0.11.1", "ariadne.alfredui/scripts/ariadne": "0.11.1", "info.plist": "0.11.1"}


@pytest.mark.parametrize(
    ("read", "text", "expected"),
    [
        (check_release.cargo_version, '[package]\nname = "ariadne"\nversion = "0.11.1"\nedition = "2021"\n', "0.11.1"),
        (check_release.lock_version, '[[package]]\nname = "adler"\nversion = "1.0.2"\n\n[[package]]\nname = "ariadne"\nversion = "0.11.1"\n', "0.11.1"),
        (check_release.wrapper_version, "#!/bin/sh\nversion=0.11.1\nhere=${0%/*}\n", "0.11.1"),
    ],
)
def test_reads_the_version_from_each_place(read, text, expected):
    assert read(text) == expected, f"{read.__name__} should read {expected}"


@pytest.mark.parametrize(
    ("versions", "tag", "expected"),
    [
        (AGREEING, "", []),
        (AGREEING, "v0.11.1", []),
        (AGREEING, "v0.12.0", ["the tag is v0.12.0, the version is 0.11.1"]),
        ({**AGREEING, "info.plist": "0.11.0"}, "", ["info.plist says 0.11.0, rust/Cargo.toml says 0.11.1"]),
        ({**AGREEING, "rust/Cargo.lock": "0.10.0"}, "v0.11.1", ["rust/Cargo.lock says 0.10.0, rust/Cargo.toml says 0.11.1"]),
    ],
)
def test_names_every_place_that_disagrees(versions, tag, expected):
    assert check_release.problems(versions, tag) == expected, f"problems should be {expected} for tag {tag!r}"


@pytest.mark.parametrize(
    ("tags", "tag", "expected"),
    [
        (["v0.10.0", "v0.11.0", "v0.11.1"], "v0.11.1", "v0.11.0"),
        (["v0.10.0", "v0.11.0", "v0.11.1"], "v0.11.0", "v0.10.0"),
        (["v0.2.0"], "v0.2.0", ""),
        ([], "v0.2.0", ""),
    ],
)
def test_finds_the_tag_before_a_release(tags, tag, expected):
    assert release_notes.previous_tag(tags, tag) == expected, f"the tag before {tag} should be {expected!r}"


def test_notes_are_a_section_per_commit_without_trailers():
    messages = ["Add reminders\n\nA time first makes one.\n\nCo-Authored-By: Someone <a@b.c>\nClaude-Session: https://example.test/x\n", "\n", "Match areas by prefix\n"]
    expected = "### Add reminders\n\nA time first makes one.\n\n### Match areas by prefix"
    assert release_notes.notes(messages) == expected, "notes should head each commit with its subject and drop trailers"
