.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1915 demo
serve: build
	./bin/ara1915 serve
grafico: build
	./bin/ara1915 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1915 grafico /tmp/ara1915-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1915-grafico-check.svg
	./bin/ara1915 demo > /dev/null
	./bin/ara1915 emulsion exemplo/emulsao.json > /dev/null
clean:
	cargo clean
