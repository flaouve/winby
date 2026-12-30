#!/usr/bin/env bats

@test "check-env exits 0 in non-strict mode" {
  run bash "$BATS_TEST_DIRNAME/../scripts/check-env.sh"
  [ "$status" -eq 0 ]
  [[ "$output" == *"podman"* ]]
  [[ "$output" == *"/dev/kvm"* ]]
}

@test "check-env exits non-zero in strict mode when dependencies are missing" {
  run env PATH="/nonexistent" CHECK_ENV_STRICT=1 /usr/bin/bash "$BATS_TEST_DIRNAME/../scripts/check-env.sh"
  [ "$status" -eq 1 ]
  [[ "$output" == *"[MISSING]"* ]]
}
