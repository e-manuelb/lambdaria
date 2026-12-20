# Stage 0: the skeleton runs

The ticket service starts small: one route that says it is alive. In this
stage you get the project running on your machine and see its first test
pass, here and on GitHub Actions.

## What the service must do

- Listen on the port in the `PORT` environment variable (8080 if it is not
  set).
- Answer `GET /health` with `200 OK` and the JSON body `{"status":"ok"}`.

The template already does both, so this stage is about the tools: build,
run, call and test.

## Run it

```sh
cargo run
```

In another terminal:

```sh
curl -i http://localhost:8080/health
```

You should see `HTTP/1.1 200 OK` and `{"status":"ok"}`. Stop the service
with Ctrl-C.

## Run the stage suite

The suite starts your service on a free port and calls it over HTTP:

```sh
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_0
```

The first line copies the suites from your own `stages/` folder, which is
handy while you work. On GitHub, the workflow downloads the official suites
at the tag in `lambdaria.toml` instead; run `scripts/fetch-suites.sh`
without the variable to do the same here.

## Done when

`lambdaria / stage-0` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
