.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1935 demo
serve: build
	./bin/ara1935 serve
grafico: build
	./bin/ara1935 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1935 grafico /tmp/ara1935-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1935-grafico-check.svg
	./bin/ara1935 demo > /dev/null
	./bin/ara1935 plan exemplo/inventory.json > /dev/null
clean:
	cargo clean
