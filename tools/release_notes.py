"""Print the notes for a release: the messages of the commits since the tag before it."""
import subprocess
import sys

TRAILERS = ("Co-Authored-By:", "Claude-Session:", "Signed-off-by:")
BUMP = "Bump the version to "


def git(*args: str) -> str:
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def previous_tag(tags: list[str], tag: str) -> str:
    earlier = tags[: tags.index(tag)] if tag in tags else tags
    return earlier[-1] if earlier else ""


def without_trailers(message: str) -> str:
    kept = [line for line in message.splitlines() if not line.startswith(TRAILERS)]
    return "\n".join(kept).strip()


def as_section(message: str) -> str:
    subject, _, body = without_trailers(message).partition("\n")
    return f"### {subject}\n\n{body.strip()}".strip()


def is_news(message: str) -> bool:
    return bool(message.strip()) and not message.strip().startswith(BUMP)


def notes(messages: list[str]) -> str:
    return "\n\n".join(as_section(message) for message in messages if is_news(message))


def main(tag: str) -> None:
    tags = git("tag", "--list", "v*", "--sort=version:refname").split()
    since = previous_tag(tags, tag)
    span = f"{since}..{tag}" if since else tag
    messages = git("log", "--reverse", "--no-merges", "--format=%B%x00", span).split("\x00")
    print(notes(messages))


if __name__ == "__main__":
    main(sys.argv[1])
