import pytest

import bump_version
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


def test_notes_leave_out_the_version_bumps():
    messages = ["Add reminders\n", "Bump the version to 0.12.7\n"]
    assert release_notes.notes(messages) == "### Add reminders", "notes should not list the commit that only bumps the version"


@pytest.mark.parametrize(
    ("current", "tags", "expected"),
    [
        ("0.12.6", ["v0.12.5", "v0.12.6"], "0.12.7"),
        ("0.12.9", ["v0.12.9"], "0.12.10"),
        ("0.13.0", ["v0.12.5", "v0.12.6"], "0.13.0"),
        ("1.0.0", [], "1.0.0"),
    ],
)
def test_the_next_version_is_one_patch_up_unless_the_merge_set_one(current, tags, expected):
    assert bump_version.next_version(current, tags) == expected, f"after {current} with tags {tags} the release should be {expected}"


@pytest.mark.parametrize(
    ("bump", "read", "text"),
    [
        (bump_version.bumped_cargo, check_release.cargo_version, '[package]\nname = "ariadne"\nversion = "0.11.1"\n\n[dependencies]\nchrono = { version = "0.4" }\n'),
        (bump_version.bumped_lock, check_release.lock_version, 'version = 4\n\n[[package]]\nname = "adler"\nversion = "1.0.2"\n\n[[package]]\nname = "ariadne"\nversion = "0.11.1"\n'),
        (bump_version.bumped_wrapper, check_release.wrapper_version, "#!/bin/sh\nversion=0.11.1\nhere=${0%/*}\n"),
    ],
)
def test_a_bump_changes_the_version_and_nothing_else(bump, read, text):
    bumped = bump(text, "0.11.2")
    assert read(bumped) == "0.11.2", f"{bump.__name__} should write the version where {read.__name__} reads it"
    assert bumped == text.replace("0.11.1", "0.11.2"), f"{bump.__name__} should leave every other line as it was"


def test_a_bump_writes_every_place_the_check_reads(tmp_path):
    places = {"rust/Cargo.toml": '[package]\nversion = "0.11.1"\n', "rust/Cargo.lock": 'name = "ariadne"\nversion = "0.11.1"\n', "ariadne.alfredui/scripts/ariadne": "version=0.11.1\n"}
    for place, text in places.items():
        (tmp_path / place).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / place).write_text(text)
    bump_version.write(tmp_path, "0.11.2")
    written = {place: (tmp_path / place).read_text() for place in places}
    assert written == {place: text.replace("0.11.1", "0.11.2") for place, text in places.items()}, "write should bump the manifest, the lock and the wrapper"
