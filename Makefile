VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' rust/Cargo.toml | head -1)
PACKAGE := dist/Ariadne-$(VERSION).alfredworkflow

TARGETS := aarch64-apple-darwin x86_64-apple-darwin
PROGRAMS := ariadne ariadne-timeline

.PHONY: test ui plist check bin unpack package

test:
	cd rust && cargo test --features window

# both programs for both kinds of Mac, as a release ships them; elsewhere, for this machine
bin:
	rm -rf bin && mkdir -p bin
ifeq ($(shell uname),Darwin)
	rustup target add $(TARGETS)
	cd rust && for target in $(TARGETS); do cargo build --release --locked --features window --target $$target || exit 1; done
	for name in $(PROGRAMS); do lipo -create -output bin/$$name $(foreach target,$(TARGETS),rust/target/$(target)/release/$$name) && codesign --force --sign - bin/$$name || exit 1; done
else
	cd rust && cargo build --release --locked --features window
	cp $(addprefix rust/target/release/,$(PROGRAMS)) bin/
endif

ui:
	python3 tools/build_ui.py ariadne.alfredui

plist:
	python3 tools/sync_plist.py $(VERSION)

check:
	python3 tools/check_release.py

# the programs a Mac built, out of the workflow found under FROM
unpack:
	rm -rf bin
	unzip -o -q "$$(find $(FROM) -name '*.alfredworkflow' | head -1)" 'bin/*'
	test -x bin/ariadne -a -x bin/ariadne-timeline

package: plist
	mkdir -p dist
	rm -f $(PACKAGE)
	zip -qr $(PACKAGE) info.plist README.md docs ariadne.alfredui rust $$(test -d bin && echo bin) -x 'rust/target/*'
	@echo $(PACKAGE)
