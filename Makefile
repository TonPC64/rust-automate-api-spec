.PHONY: prepare install re-hooks generate.api-spec dev.document

prepare:
	@echo "Install pre-commit..."
	brew install pre-commit

install:
	@echo "Fetch rust and node dependencies..."
	cargo fetch
	cd document && npm install

re-hooks:
	@echo "Re-install pre-commit hooks..."
	pre-commit install -f --install-hooks

generate.api-spec:
	@echo "Rust generate api specs..."
	cargo fmt --all
	cargo run -p spec-gen

dev.document:
	@make generate.api-spec
	@echo "Start document server..."
	cd document && npm start
