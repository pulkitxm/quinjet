CARGO ?= cargo
NIGHTLY ?= nightly
COVERAGE_MIN ?= 65

define preserve-lockfiles
	lock_dir=$$(mktemp -d); \
		cp Cargo.lock "$$lock_dir/Cargo.lock"; \
		cp fuzz/Cargo.lock "$$lock_dir/fuzz-Cargo.lock"; \
		trap 'cp "$$lock_dir/Cargo.lock" Cargo.lock; cp "$$lock_dir/fuzz-Cargo.lock" fuzz/Cargo.lock; rm -rf "$$lock_dir"' EXIT; \
		$(1)
endef

.PHONY: ci ci-fast deep fmt fmt-check lint lint-nightly test doc msrv build package \
	install-check comments rust-sizes secrets homebrew winget ppa typos spellcheck deny audit osv sbom unused sort hack wiki \
	coverage shell actions yaml markdown toml editorconfig ruff miri careful sanitize mutants \
	minimal-versions udeps bloat optimization-docs tools tools-deep

ci: fmt-check lint test doc comments rust-sizes secrets homebrew winget ppa typos spellcheck deny audit osv unused sort hack \
	shell actions yaml markdown toml editorconfig ruff wiki package

ci-fast: fmt-check lint test comments rust-sizes secrets

fmt:
	$(CARGO) fmt --all

fmt-check:
	$(CARGO) fmt --all -- --check

lint:
	$(CARGO) clippy --all-targets --all-features --locked -- -D warnings

lint-nightly:
	$(CARGO) +$(NIGHTLY) clippy --all-targets --all-features -- -D warnings

test:
	$(CARGO) test --all-features --locked
	$(CARGO) test --no-default-features --locked

doc:
	RUSTDOCFLAGS="-D warnings -D rustdoc::broken_intra_doc_links -D rustdoc::private_intra_doc_links" \
		$(CARGO) doc --no-deps --all-features --document-private-items --locked

msrv:
	$(CARGO) +1.88 check --all-targets --all-features --locked

build:
	$(CARGO) build --release --locked

package:
	$(CARGO) package --locked

install-check: build
	rm -rf /tmp/quinjet-install
	$(CARGO) install --path . --locked --root /tmp/quinjet-install
	HOME=/tmp/quinjet-install/home XDG_DATA_HOME=/tmp/quinjet-install/data SHELL=/bin/bash \
		PATH=/tmp/quinjet-install/bin:$$PATH /tmp/quinjet-install/bin/quinjet --version
	test -s /tmp/quinjet-install/data/bash-completion/completions/quinjet
	test -L /tmp/quinjet-install/bin/q
	HOME=/tmp/quinjet-install/home XDG_DATA_HOME=/tmp/quinjet-install/data SHELL=/bin/bash \
		PATH=/tmp/quinjet-install/bin:$$PATH q --version
	test -s /tmp/quinjet-install/home/.local/state/quinjet/bash-installed
	test -s /tmp/quinjet-install/home/.local/state/quinjet/shortcut-installed
	HOME=/tmp/quinjet-install/home XDG_DATA_HOME=/tmp/quinjet-install/data SHELL=/bin/bash \
		/tmp/quinjet-install/bin/quinjet --help >/dev/null

homebrew:
	python3 scripts/homebrew_formula.py --selftest
	sh scripts/update_homebrew_tap.sh --selftest

winget:
	python3 scripts/winget_manifest.py --selftest

ppa:
	python3 scripts/ppa_source.py --selftest

comments:
	python3 scripts/check_comments.py --selftest
	python3 scripts/check_comments.py

rust-sizes:
	python3 scripts/check_rust_sizes.py --selftest
	python3 scripts/check_rust_sizes.py

secrets:
	python3 scripts/check_secrets.py --selftest
	python3 scripts/check_secrets.py

typos:
	typos

deny:
	$(call preserve-lockfiles,$(CARGO) deny --all-features check)

audit:
	$(CARGO) audit --deny warnings

unused:
	$(call preserve-lockfiles,$(CARGO) machete --with-metadata && $(CARGO) shear)

sort:
	$(CARGO) sort --check --check-format

spellcheck:
	$(CARGO) spellcheck --code 1 check

sbom:
	$(CARGO) cyclonedx --format json --all-features

osv:
	osv-scanner scan source --config osv-scanner.toml --recursive .

miri:
	MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-strict-provenance" $(CARGO) +$(NIGHTLY) miri test --all-features

careful:
	$(CARGO) +$(NIGHTLY) careful test --all-features

sanitize:
	RUSTFLAGS="-Zsanitizer=address" $(CARGO) +$(NIGHTLY) test --all-features \
		--target x86_64-unknown-linux-gnu -Zbuild-std

mutants:
	$(CARGO) mutants --no-shuffle --in-place --timeout 120

minimal-versions:
	$(CARGO) minimal-versions check --all-targets --all-features

udeps:
	$(CARGO) +$(NIGHTLY) udeps --all-targets --all-features

bloat:
	$(CARGO) bloat --release --crates -n 30

deep: miri careful sanitize mutants minimal-versions udeps bloat

hack:
	$(call preserve-lockfiles,$(CARGO) fetch --locked && $(CARGO) hack --feature-powerset --no-dev-deps check --offline)

coverage:
	$(CARGO) llvm-cov --all-features --locked --fail-under-lines $(COVERAGE_MIN)

shell:
	shellcheck --severity=style --enable=all install.sh tests/install.sh scripts/build_apt_repository.sh scripts/update_homebrew_tap.sh scripts/submit_winget.sh scripts/build_ppa_sources.sh scripts/test_ppa_package.sh scripts/build_linux_repositories.sh scripts/test_linux_repositories.sh scripts/publish_npm.sh scripts/stage_snap.sh scripts/test_snap.sh
	shfmt --diff --indent 4 --case-indent install.sh tests/install.sh scripts/build_apt_repository.sh scripts/update_homebrew_tap.sh scripts/submit_winget.sh scripts/build_ppa_sources.sh scripts/test_ppa_package.sh scripts/build_linux_repositories.sh scripts/test_linux_repositories.sh scripts/publish_npm.sh scripts/stage_snap.sh scripts/test_snap.sh

actions:
	actionlint
	zizmor --persona=pedantic .github/workflows

yaml:
	yamllint --strict .

markdown:
	markdownlint-cli2

toml:
	taplo fmt --check --diff
	taplo lint

editorconfig:
	editorconfig-checker

ruff:
	ruff check scripts
	ruff format --check scripts

optimization-docs:
	python3 scripts/check_optimization_docs.py --check

wiki: optimization-docs
	python3 scripts/sync_wiki.py --check

tools:
	$(CARGO) install cargo-deny cargo-audit cargo-machete cargo-shear cargo-hack cargo-llvm-cov \
		cargo-nextest cargo-sort cargo-spellcheck cargo-cyclonedx typos-cli taplo-cli

tools-deep:
	$(CARGO) install cargo-mutants cargo-careful cargo-minimal-versions cargo-udeps cargo-bloat \
		cargo-outdated cargo-msrv osv-scanner
