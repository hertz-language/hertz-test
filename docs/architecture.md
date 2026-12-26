# Testing architecture

Test sources -> discovery -> descriptors -> isolated execution adapter -> assertions -> structured outcomes -> reporters. Native `.hz` discovery and execution require a stable compiler/runtime API. Passed, failed, ignored and infrastructure-error outcomes remain distinct. Categories: unit, integration, language conformance, compile-fail diagnostics, ABI, property and fuzz tests.
