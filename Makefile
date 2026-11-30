VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' rust/Cargo.toml | head -1)
PACKAGE := dist/Ariadne-$(VERSION).alfredworkflow

.PHONY: test ui plist check package

test:
	cd rust && cargo test

ui:
	python3 tools/build_ui.py ariadne.alfredui

plist:
	python3 tools/sync_plist.py $(VERSION)

check:
	python3 tools/check_release.py

package: plist
	mkdir -p dist
	rm -f $(PACKAGE)
	zip -qr $(PACKAGE) info.plist README.md TESTING.md ariadne.alfredui rust -x 'rust/target/*'
	@echo $(PACKAGE)
