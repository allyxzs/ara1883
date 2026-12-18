.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1883 demo
serve: build
	./bin/ara1883 serve
grafico: build
	./bin/ara1883 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1883 grafico /tmp/ara1883-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1883-grafico-check.svg
	./bin/ara1883 demo > /dev/null
	./bin/ara1883 surge exemplo/gates.json > /dev/null
clean:
	cargo clean
