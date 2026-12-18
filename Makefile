.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1951 demo
grafico:
	./bin/ara1951 grafico assets/grafico.svg
serve:
	./bin/ara1951 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1951 grafico /tmp/ara1951-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1951-grafico-check.svg
	./bin/ara1951 demo > /dev/null
	./bin/ara1951 atlas exemplo/filter.json > /dev/null
clean:
	cargo clean
