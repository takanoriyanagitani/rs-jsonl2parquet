#!/bin/sh

pname="./sample.d/out.parquet"

jq -c -n '[
	{
		"timestamp":"2025-09-09T04:10:34.012345Z",
		"is_active":true,
		"message":"helo,wrld",
		"serial":42,
		"value":42.195,
		"started":"2025-01-01"
	},
	{
		"timestamp":"2025-08-09T04:10:34.012345Z",
		"is_active":true,
		"message":"hello, world",
		"serial":634,
		"value":2.99792458,
		"started":"2025-01-01"
	}
]' |
	jq -c '.[]'	|
	./jsonl2parquet \
		--schema-filename=./sample.d/sample-schema.json \
		--output-parquet-filename="${pname}"

rsql --url "parquet://${pname}" -- "SELECT * FROM out"
