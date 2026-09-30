require "open3"
require "tmpdir"
require "yaml"

root = File.expand_path("../..", __dir__)
workflow = YAML.safe_load(File.read(File.join(root, ".github/workflows/ci.yml")), permitted_classes: [], aliases: false)
jobs = workflow.fetch("jobs")
abort "workflow must limit the token to read-only contents" unless workflow.fetch("permissions") == { "contents" => "read" }
abort "workflow must not reference repository secrets" if workflow.to_s.include?("secrets.")
abort "workflow must not cancel active jobs" unless workflow.fetch("concurrency")["cancel-in-progress"] == false

owner = "github.event_name == 'pull_request' && github.event.pull_request.head.repo.full_name == github.repository"
prepare = jobs.fetch("prepare")
runner = prepare.fetch("runs-on")
%w[github.repository_id github.event.pull_request.number github.run_id github.run_attempt].each do |field|
  abort "runner route omits #{field}" unless runner.include?(field)
end
abort "trusted PR route omits generic labels" unless runner.include?('"self-hosted","linux","x64","generic"')
abort "trusted PR route omits run lease label" unless runner.include?("pr-{0}-{1}-run-{2}-attempt-{3}")
abort "fork PR route must use hosted runners" unless runner.include?("ubuntu-latest")

clean_guard = prepare.fetch("steps").find { |step| step["name"] == "Refuse contaminated prepared PR worktree" }
abort "owner PRs must reject dirty prepared worktrees" unless clean_guard && clean_guard["if"] == owner && clean_guard["run"].include?("git status --porcelain=v1 --untracked-files=all") && clean_guard["run"].include?("exit 1")

Dir.mktmpdir("ci-runner-worktree-") do |repo|
  system("git", "init", "-q", repo) or abort "could not create clean worktree fixture"
  _out, _err, clean_status = Open3.capture3({}, "bash", "-euo", "pipefail", "-c", clean_guard["run"], chdir: repo)
  abort "clean prepared worktree rejected" unless clean_status.success?
  File.write(File.join(repo, "stale-runner-file"), "stale\n")
  _out, _err, dirty_status = Open3.capture3({}, "bash", "-euo", "pipefail", "-c", clean_guard["run"], chdir: repo)
  abort "dirty prepared worktree accepted" if dirty_status.success?
end

route = prepare.fetch("steps").find { |step| step["id"] == "route" }.fetch("run")
abort "route output must be run scoped" unless route.include?("RUN_ID") && route.include?("RUN_ATTEMPT")
abort "owner PRs must verify the broker-prepared SHA" unless prepare.fetch("steps").any? { |step| step["name"] == "Verify broker-prepared PR source" && step["if"] == owner && step["run"].include?("git rev-parse HEAD") && step["run"].include?("$GITHUB_SHA") }

%w[fmt clippy test docs].each do |name|
  job = jobs.fetch(name)
  abort "#{name} does not depend on prepare" unless job.fetch("needs") == "prepare" || job.fetch("needs") == ["prepare"]
  abort "#{name} must be an independent owner PR gate" unless job.fetch("if").include?("github.event.pull_request.head.repo.full_name == github.repository")
  abort "#{name} must not checkout a same-repository PR" if job.fetch("steps").any? { |step| step["uses"].to_s.start_with?("actions/checkout@") && step["if"].to_s.include?("github.event_name == 'pull_request'") }
  guard = job.fetch("steps").find { |step| step["name"] == "Verify prepared source SHA" }
  abort "#{name} must verify the prepared source SHA" unless guard && guard["if"] == "github.event_name == 'pull_request'" && guard["run"].include?("$GITHUB_SHA")
end

fork_job = jobs.fetch("fork-pr")
abort "fork job must be hosted" unless fork_job.fetch("runs-on") == "ubuntu-latest"
checkout = fork_job.fetch("steps").find { |step| step["uses"] == "actions/checkout@v4" }
abort "fork job must have one checkout" unless fork_job.fetch("steps").count { |step| step["uses"] == "actions/checkout@v4" } == 1
abort "fork checkout must pin github.sha without credentials" unless checkout.dig("with", "ref") == "${{ github.sha }}" && checkout.dig("with", "persist-credentials") == false
abort "fork job must verify github.sha" unless fork_job.fetch("steps").any? { |step| step["name"] == "Verify fork checkout SHA" && step["run"].include?("$GITHUB_SHA") }
fork_run = fork_job.fetch("steps").find { |step| step["name"] == "Run independent fork gates" }.fetch("run")
abort "fork outputs must be run scoped" unless fork_run.include?("$GITHUB_RUN_ID") && fork_run.include?("$GITHUB_RUN_ATTEMPT")
abort "fork gates must run in parallel" unless fork_run.scan(/& [a-z_]+_pid=\$!/).length == 4

aggregate = jobs.fetch("required-gate")
abort "required aggregate must always run" unless aggregate.fetch("if").include?("always()")
abort "required aggregate must include every gate" unless Array(aggregate.fetch("needs")) == %w[prepare fmt clippy test docs fork-pr]
abort "required aggregate must run on the self-hosted pool, hosted minutes are billing-blocked" unless aggregate.fetch("runs-on") == %w[self-hosted linux x64 generic]
aggregate_run = aggregate.fetch("steps").find { |step| step["name"] == "Require every applicable gate to pass" }.fetch("run")
Dir.mktmpdir("ci-runner-contract-") do |repo|
  good = { "IS_FORK_PR" => "false", "PREPARE_RESULT" => "success", "FMT_RESULT" => "success", "CLIPPY_RESULT" => "success", "TEST_RESULT" => "success", "DOCS_RESULT" => "success", "FORK_RESULT" => "skipped" }
  _out, _err, status = Open3.capture3(good, "bash", "-euo", "pipefail", "-c", aggregate_run, chdir: repo)
  abort "aggregate rejected successful owner gates" unless status.success?
  %w[failure cancelled skipped].each do |bad|
    bad_env = good.merge("TEST_RESULT" => bad)
    _out, _err, bad_status = Open3.capture3(bad_env, "bash", "-euo", "pipefail", "-c", aggregate_run, chdir: repo)
    abort "aggregate accepted TEST_RESULT=#{bad}" if bad_status.success?
  end
end

puts "CI runner workflow contract passed"
