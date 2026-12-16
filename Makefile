# ARA 221 — Família Conectada
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara221 demo

serve: build
	./bin/ara221 serve

grafico: build
	./bin/ara221 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara221 grafico /tmp/grafico-221.svg
	diff assets/grafico.svg /tmp/grafico-221.svg
	./bin/ara221 semana exemplo/familia.jsonl > /dev/null

clean:
	cargo clean
