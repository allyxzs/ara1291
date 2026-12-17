.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1291 demo
serve: build
	./bin/ara1291 serve
grafico: build
	./bin/ara1291 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1291 grafico .grafico-check.svg && diff assets/grafico.svg .grafico-check.svg; status=$$?; rm -f .grafico-check.svg; exit $$status
	./bin/ara1291 demo > /dev/null
	./bin/ara1291 diagnose exemplo/diagnostico.json > /dev/null
clean:
	cargo clean
