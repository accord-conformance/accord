# `zend-artifact` candidates in php-8.6.1

1520 of 24082 tests match a heuristic of SPEC §3 and have no reviewed verdict. 0 more match and
are reviewed. A match is only a suggestion: a test can use a
listed setting or function and still check behavior that every engine should have. Each candidate
is scored until an entry in `classification/` that people have reviewed says otherwise.

| Heuristic | Candidates | Passed by zend | Passed by zphp | Passed by php-rust |
|---|--:|--:|--:|--:|
| `--XLEAK--` | 10 | 1 | 1 | 1 |
| `opcache. in --INI--` | 1125 | 1074 | 310 | 202 |
| `zend_test in --EXTENSIONS--` | 351 | 326 | 0 | 0 |
| `memory_get_usage` | 40 | 27 | 31 | 10 |
| `gc_status` | 7 | 7 | 7 | 1 |
| `debug_zval_dump` | 37 | 30 | 20 | 0 |
| `ZEND_DEBUG` | 0 | 0 | 0 | 0 |

A test can match several heuristics.

## Zend/tests (43)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [GHSA-8mjj-2r7p-4hg2.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/GHSA-8mjj-2r7p-4hg2.phpt) | `opcache.jit=disable` | pass | pass | fail |
| [arginfo_zpp_mismatch.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/arginfo_zpp_mismatch.phpt) | `debug_zval_dump` | pass | pass | fail |
| [arginfo_zpp_mismatch_strict.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/arginfo_zpp_mismatch_strict.phpt) | `debug_zval_dump` | pass | pass | fail |
| [bug30820.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/bug30820.phpt) | `opcache.optimization_level=0` | pass | pass | fail |
| [bug55156.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/bug55156.phpt) | `opcache.save_comments=1` | pass | pass | pass |
| [bug60825.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/bug60825.phpt) | `debug_zval_dump` | pass | pass | fail |
| [bug78335_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/bug78335_2.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [bug79514.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/bug79514.phpt) | `memory_get_usage` | pass | pass | pass |
| [call_to_deprecated_function_args.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/call_to_deprecated_function_args.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [compound_assign_failure.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/compound_assign_failure.phpt) | `opcache.optimization_level=0` | pass | pass | fail |
| [gc_054.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gc_054.phpt) | `gc_status` | pass | pass | fail |
| [gh10072-2.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh10072-2.phpt) | `opcache.jit=disable`, `zend_test` | pass | missing-capability | missing-capability |
| [gh10072.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh10072.phpt) | `opcache.jit=disable`, `zend_test` | pass | missing-capability | missing-capability |
| [gh10469.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh10469.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh12366.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh12366.phpt) | `opcache.enable_cli=1`, `opcache.file_update_protection=1` | pass | missing-capability | missing-capability |
| [gh13670_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh13670_001.phpt) | `gc_status` | pass | pass | timeout |
| [gh13670_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh13670_002.phpt) | `gc_status` | pass | pass | timeout |
| [gh13670_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh13670_003.phpt) | `gc_status` | pass | pass | timeout |
| [gh14626.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh14626.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh18756.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh18756.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh19543-001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh19543-001.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh19543-002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh19543-002.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh8548.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh8548.phpt) | `memory_get_usage` | pass | pass | fail |
| [gh8548_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gh8548_2.phpt) | `memory_get_usage` | pass | pass | fail |
| [internal_class_variance.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/internal_class_variance.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [memory_limit_gc_cached_chunks.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/memory_limit_gc_cached_chunks.phpt) | `memory_get_usage` | pass | pass | crash |
| [oom_SplFixedArray___unserialize.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_SplFixedArray___unserialize.phpt) | `memory_get_usage` | pass | pass | fail |
| [oom_SplFixedArray___wakeup.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_SplFixedArray___wakeup.phpt) | `memory_get_usage` | pass | pass | fail |
| [oom_SplFixedArray_copy_ctor.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_SplFixedArray_copy_ctor.phpt) | `memory_get_usage` | pass | pass | fail |
| [oom_SplFixedArray_fromArray_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_SplFixedArray_fromArray_002.phpt) | `memory_get_usage` | pass | pass | fail |
| [oom_after_main_script.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_after_main_script.phpt) | `opcache.optimization_level=0` | pass | pass | fail |
| [oom_error_get_last.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_error_get_last.phpt) | `opcache.optimization_level=0` | pass | pass | crash |
| [oom_hard_limit_exceeded.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_hard_limit_exceeded.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [oom_soft_limit_in_callback.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_soft_limit_in_callback.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [oom_unserialize_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_unserialize_007.phpt) | `memory_get_usage` | pass | pass | fail |
| [oom_unserialize_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oom_unserialize_008.phpt) | `memory_get_usage` | pass | pass | fail |
| [oss_fuzz_417078295.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/oss_fuzz_417078295.phpt) | `debug_zval_dump` | pass | fail | fail |
| [overloaded_func_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/overloaded_func_001.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [overloaded_func_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/overloaded_func_002.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [singleton_array.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/singleton_array.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [unified_arg_infos_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/unified_arg_infos_001.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [vm_interrupt_rearm.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/vm_interrupt_rearm.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_alloc_realloc_shrink_boundary.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_alloc_realloc_shrink_boundary.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/ArrayAccess (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bug63217.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/ArrayAccess/bug63217.phpt) | `opcache.enable_cli=1`, `opcache.enable=1`, `opcache.optimization_level=-1` | pass | pass | pass |

## Zend/tests/attributes (8)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [016_custom_attribute_validation.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/016_custom_attribute_validation.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [constants/ast_export.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/constants/ast_export.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [constants/repeatable-internal.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/constants/repeatable-internal.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [delayed_target_validation/opcache_validator_errors.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/delayed_target_validation/opcache_validator_errors.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/opcache_validator_errors.inc`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [nodiscard/006.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/nodiscard/006.phpt) | `opcache.jit=disable`, `zend_test` | pass | missing-capability | missing-capability |
| [nodiscard/007.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/nodiscard/007.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [nodiscard/009.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/nodiscard/009.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [nodiscard/010.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/attributes/nodiscard/010.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/backtrace (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bug_debug_backtrace_replace_zend_execute_ex.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/backtrace/bug_debug_backtrace_replace_zend_execute_ex.phpt) | `opcache.jit=disable`, `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/class_alias (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bug54268.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/class_alias/bug54268.phpt) | `opcache.jit=disable` | pass | pass | fail |

## Zend/tests/clone (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [gh25788.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/clone/gh25788.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |

## Zend/tests/closures (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [gh19653_3.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/closures/gh19653_3.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/concat (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bug79836.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/concat/bug79836.phpt) | `opcache.optimization_level = 0x7FFEBFFF & ~0x400` | pass | pass | pass |
| [bug79836_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/concat/bug79836_1.phpt) | `opcache.optimization_level = 0x7FFEBFFF & ~0x400` | pass | pass | pass |

## Zend/tests/constants (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [class_constants_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/constants/class_constants_005.phpt) | `opcache.enable_cli=0` | pass | pass | pass |
| [const_deprecation.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/constants/const_deprecation.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh18463-class-constant.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/constants/gh18463-class-constant.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/constexpr (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [constant_expressions_classes.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/constexpr/constant_expressions_classes.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |

## Zend/tests/enum (11)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [cases-refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/cases-refcount.phpt) | `debug_zval_dump` | pass | pass | fail |
| [comparison-internal.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/comparison-internal.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh10346.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/gh10346.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [implements-internal.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/implements-internal.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [instanceof-backed-enum.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/instanceof-backed-enum.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [instanceof-unitenum.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/instanceof-unitenum.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [internal_enums.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/internal_enums.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [internal_enums_strict_types.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/internal_enums_strict_types.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [no-clone-internal.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/no-clone-internal.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [no-dynamic-properties-internal.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/no-dynamic-properties-internal.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [unserialize-refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/enum/unserialize-refcount.phpt) | `debug_zval_dump` | pass | pass | fail |

## Zend/tests/exceptions (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bug78239.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/exceptions/bug78239.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/first_class_callable (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [constexpr/gh22782.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/first_class_callable/constexpr/gh22782.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/gh22782.inc`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |

## Zend/tests/function_arguments (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [sensitive_parameter_value.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/function_arguments/sensitive_parameter_value.phpt) | `debug_zval_dump` | pass | pass | fail |

## Zend/tests/gc (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [gc_037.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gc/gc_037.phpt) | `gc_status` | pass | pass | pass |
| [gc_045.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gc/gc_045.phpt) | `gc_status` | pass | pass | fail |
| [gc_049.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/gc/gc_049.phpt) | `gc_status` | pass | pass | timeout |

## Zend/tests/in-de-crement (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [decrement_with_castable_objects_no_subtraction.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/in-de-crement/decrement_with_castable_objects_no_subtraction.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [increment_with_castable_objects_no_addition.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/in-de-crement/increment_with_castable_objects_no_addition.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/inheritance (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [gh16508.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/inheritance/gh16508.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [inherit_internal_static.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/inheritance/inherit_internal_static.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/lazy_objects (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [gh23842.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/lazy_objects/gh23842.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [init_trigger_debug_zval_dump.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/lazy_objects/init_trigger_debug_zval_dump.phpt) | `debug_zval_dump` | pass | pass | fail |
| [oss_fuzz_536440507.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/lazy_objects/oss_fuzz_536440507.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |

## Zend/tests/magic_methods (4)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bug43450.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/magic_methods/bug43450.phpt) | `opcache.enable_cli=0`, `memory_get_usage` | pass | pass | pass |
| [bug73288.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/magic_methods/bug73288.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [bug78973.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/magic_methods/bug78973.phpt) | `opcache.optimization_level=0` | pass | pass | fail |
| [stringable_internal_class.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/magic_methods/stringable_internal_class.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/namespaces (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [ns_026.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/namespaces/ns_026.phpt) | `opcache.optimization_level=0` | pass | pass | pass |

## Zend/tests/offsets (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [internal_handlers.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/offsets/internal_handlers.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [internal_handlers_extended.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/offsets/internal_handlers_extended.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [runtime_compile_time_offset_access.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/offsets/runtime_compile_time_offset_access.phpt) | `opcache.file_update_protection=1` | pass | pass | fail |

## Zend/tests/partial_application (30)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [cache_freed_declaring_site_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/cache_freed_declaring_site_005.phpt) | `opcache.enable_cli=0` | pass | pass | fail |
| [const_arg_opt.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/const_arg_opt.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | fail | fail |
| [const_arg_opt_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/const_arg_opt_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [const_arg_opt_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/const_arg_opt_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [const_arg_opt_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/const_arg_opt_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [constexpr_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/constexpr_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/constexpr_015.inc`, `opcache.file_cache_only=0` | pass | fail | fail |
| [default_const_expr_shm.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/default_const_expr_shm.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [map_ptr_last.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/map_ptr_last.phpt) | `opcache.file_update_protection=0` | pass | pass | skip |
| [observers.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/observers.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [pipe_optimization_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_001.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_002.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_003.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_004.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_005.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_006.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_007.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_008.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_009.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_010.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_011.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_012.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_013.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_014.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [pipe_optimization_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/pipe_optimization_015.phpt) | `opcache.opt_debug_level=0x20000`, `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [preloading.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/preloading.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/preloading.inc`, `opcache.file_cache_only=0` | pass | fail | fail |
| [references_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/references_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [variation_debug_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/variation_debug_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [variation_debug_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/variation_debug_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [variation_variadics_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/variation_variadics_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [variation_variadics_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/partial_application/variation_variadics_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | fail | fail |

## Zend/tests/property_hooks (4)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [backed_delegated_read_write.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/property_hooks/backed_delegated_read_write.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [gh17376.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/property_hooks/gh17376.phpt) | `opcache.jit_hot_func=2` | pass | pass | fail |
| [read_sibling_backing_value.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/property_hooks/read_sibling_backing_value.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [virtual_read_write.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/property_hooks/virtual_read_write.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/return_types (7)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [inheritance006.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/return_types/inheritance006.phpt) | `opcache.enable_cli=1` | pass | pass | pass |
| [inheritance007.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/return_types/inheritance007.phpt) | `opcache.enable_cli=1` | pass | pass | pass |
| [inheritance008.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/return_types/inheritance008.phpt) | `opcache.enable_cli=1` | pass | pass | pass |
| [inheritance009.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/return_types/inheritance009.phpt) | `opcache.enable_cli=1` | pass | pass | fail |
| [internal_functions001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/return_types/internal_functions001.phpt) | `opcache.jit=0`, `zend_test` | skip | missing-capability | missing-capability |
| [internal_functions002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/return_types/internal_functions002.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [internal_functions003.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/return_types/internal_functions003.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/stack_limit (15)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [stack_limit_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_001.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_002.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_003.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_004.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_005.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_006.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_007.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_008.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_009.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_010.phpt) | `zend_test` | skip | missing-capability | missing-capability |
| [stack_limit_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_011.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_012.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_013.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [stack_limit_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_014.phpt) | `zend_test` | skip | missing-capability | missing-capability |
| [stack_limit_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/stack_limit/stack_limit_015.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/traits (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bug69579.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/traits/bug69579.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/try (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [finally_interrupt_after_return.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/try/finally_interrupt_after_return.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [finally_interrupt_after_return_generator.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/try/finally_interrupt_after_return_generator.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [finally_interrupt_after_return_nested.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/try/finally_interrupt_after_return_nested.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/type_declarations (4)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [typed_properties_095.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/type_declarations/typed_properties_095.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [typed_properties_101.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/type_declarations/typed_properties_101.phpt) | `debug_zval_dump` | pass | pass | fail |
| [union_types/inheritance_internal.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/type_declarations/union_types/inheritance_internal.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [union_types/internal_trait_use_typed_union.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/type_declarations/union_types/internal_trait_use_typed_union.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/weakrefs (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [weakrefs_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/weakrefs/weakrefs_001.phpt) | `debug_zval_dump` | pass | pass | fail |

## Zend/tests/zend_ini (11)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [gh11876.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/gh11876.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_binary_prefixes.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_binary_prefixes.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_error.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_error.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_hex_prefixes.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_hex_prefixes.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_ini_set_error.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_ini_set_error.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_ini_setting_error.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_ini_setting_error.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_octal_prefixes.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_octal_prefixes.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_overflow.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_overflow.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_quantity_zero.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_quantity_zero.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [zend_ini_parse_uquantity_overflow.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zend_ini/zend_ini_parse_uquantity_overflow.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## Zend/tests/zpp (32)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [bool_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/bool_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [bool_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/bool_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [bug70914.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/bug70914.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [class-string_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/class-string_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [class-string_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/class-string_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [float_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/float_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [float_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/float_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [int_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/int_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [int_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/int_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [iterable_or_null.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/iterable_or_null.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [number_or_str_zpp_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/number_or_str_zpp_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [number_or_str_zpp_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/number_or_str_zpp_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [number_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/number_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [number_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/number_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_of_class_or_int_zpp_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_of_class_or_int_zpp_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_of_class_or_int_zpp_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_of_class_or_int_zpp_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_of_class_or_str_zpp_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_of_class_or_str_zpp_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_of_class_or_str_zpp_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_of_class_or_str_zpp_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_of_class_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_of_class_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_of_class_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_of_class_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_or_class_name_zpp_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_or_class_name_zpp_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_or_class_name_zpp_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_or_class_name_zpp_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_or_str_zpp_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_or_str_zpp_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_or_str_zpp_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_or_str_zpp_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [obj_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/obj_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [object_of_class_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/object_of_class_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [object_of_class_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/object_of_class_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [object_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/object_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [object_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/object_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [resource_zpp_specifier_strict_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/resource_zpp_specifier_strict_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [resource_zpp_specifier_weak_mode.phpt](https://github.com/php/php-src/blob/php-8.6.1/Zend/tests/zpp/resource_zpp_specifier_weak_mode.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/bz2 (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/oom_bzcompress.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/bz2/tests/oom_bzcompress.phpt) | `memory_get_usage` | missing-capability | missing-capability | missing-capability |

## ext/curl (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bug45161.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/curl/tests/bug45161.phpt) | `memory_get_usage` | missing-capability | pass | fail |
| [tests/bug65458.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/curl/tests/bug65458.phpt) | `memory_get_usage` | missing-capability | pass | pass |
| [tests/bug79199.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/curl/tests/bug79199.phpt) | `memory_get_usage` | missing-capability | pass | fail |

## ext/date (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/GHSA-gr4f-wgx5-jpfv.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/date/tests/GHSA-gr4f-wgx5-jpfv.phpt) | `zend_test` | unsupported | unsupported | unsupported |

## ext/dl_test (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/frameless_temporary_opcache.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/dl_test/tests/frameless_temporary_opcache.phpt) | `opcache.enable_cli=1`, `opcache.opt_debug_level=0x10000` | skip | missing-capability | missing-capability |
| [tests/opcache_temporary_strings.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/dl_test/tests/opcache_temporary_strings.phpt) | `opcache.enable_cli=1` | skip | missing-capability | missing-capability |

## ext/dom (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/gh17201.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/dom/tests/gh17201.phpt) | `opcache.protect_memory=1` | pass | pass | fail |
| [tests/libxml_global_state_entity_loader_bypass.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/dom/tests/libxml_global_state_entity_loader_bypass.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/enchant (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/gh25766.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/enchant/tests/gh25766.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | missing-capability | missing-capability | missing-capability |

## ext/ffi (16)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/200.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/200.phpt) | `opcache.jit=0` | missing-capability | missing-capability | missing-capability |
| [tests/300.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/300.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc`, `opcache.file_cache_only=0` | missing-capability | missing-capability | missing-capability |
| [tests/bug78270_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug78270_1.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/bug78270_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug78270_2.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/bug78761.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug78761.phpt) | `opcache.enable_cli=1`, `opcache.preload={PWD}/bug78761_preload.php` | missing-capability | missing-capability | missing-capability |
| [tests/bug79075.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug79075.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/bug79075.inc`, `opcache.file_cache_only=0` | missing-capability | missing-capability | missing-capability |
| [tests/bug79096.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug79096.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/bug79177.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug79177.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/bug79532.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug79532.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/bug80847.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug80847.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/bug_gh9090.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/bug_gh9090.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/finalize_type_bailout_leak.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/finalize_type_bailout_leak.phpt) | `memory_get_usage` | missing-capability | missing-capability | missing-capability |
| [tests/gh11934b.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/gh11934b.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/gh12905.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/gh12905.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/gh14215.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/gh14215.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/gh16013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ffi/tests/gh16013.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |

## ext/filter (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bug81708.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/filter/tests/bug81708.phpt) | `opcache.enable_cli=0` | pass | pass | pass |
| [tests/filter_throw_on_failure_leak.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/filter/tests/filter_throw_on_failure_leak.phpt) | `memory_get_usage` | pass | fail | fail |

## ext/gettext (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/gh25584.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/gettext/tests/gh25584.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | missing-capability | missing-capability | missing-capability |

## ext/gmp (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bug67917.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/gmp/tests/bug67917.phpt) | `memory_get_usage` | missing-capability | pass | pass |

## ext/intl (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/breakiter_parts_iterator_current_leak.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/intl/tests/breakiter_parts_iterator_current_leak.phpt) | `memory_get_usage` | missing-capability | pass | fail |

## ext/json (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/json_encode_oom_hooked_property_recursion_guard.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/json/tests/json_encode_oom_hooked_property_recursion_guard.phpt) | `memory_get_usage` | pass | pass | fail |

## ext/ldap (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/ldap_sasl_bind_error.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/ldap/tests/ldap_sasl_bind_error.phpt) | `--XLEAK--` | missing-capability | harness-error | missing-capability |

## ext/mbstring (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/jit_returned_input_refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mbstring/tests/jit_returned_input_refcount.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/oom_buf_growth.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mbstring/tests/oom_buf_growth.phpt) | `memory_get_usage` | pass | pass | fail |

## ext/mysqli (7)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/gh25779.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mysqli/tests/gh25779.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | missing-capability | missing-capability | missing-capability |
| [tests/mysqli_fetch_assoc_bit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mysqli/tests/mysqli_fetch_assoc_bit.phpt) | `debug_zval_dump` | missing-capability | missing-capability | skip |
| [tests/mysqli_result_references.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mysqli/tests/mysqli_result_references.phpt) | `opcache.enable=0`, `debug_zval_dump` | missing-capability | missing-capability | skip |
| [tests/mysqli_result_references_mysqlnd.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mysqli/tests/mysqli_result_references_mysqlnd.phpt) | `debug_zval_dump` | missing-capability | missing-capability | skip |
| [tests/mysqli_stmt_bind_param.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mysqli/tests/mysqli_stmt_bind_param.phpt) | `memory_get_usage` | missing-capability | missing-capability | skip |
| [tests/mysqli_stmt_bind_result_bit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mysqli/tests/mysqli_stmt_bind_result_bit.phpt) | `debug_zval_dump` | missing-capability | missing-capability | skip |
| [tests/mysqli_stmt_get_result_bit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/mysqli/tests/mysqli_stmt_get_result_bit.phpt) | `debug_zval_dump` | missing-capability | missing-capability | skip |

## ext/odbc (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/odbc_connect_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/odbc/tests/odbc_connect_001.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |

## ext/opcache (971)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/001_cli.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/001_cli.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [tests/api/opcache_preloading_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/api/opcache_preloading_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/opcache_preloading.inc`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/api/opcache_preloading_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/api/opcache_preloading_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/opcache_preloading.inc`, `opcache.preload_user={ENV:TEST_NON_ROOT_USER}`, `zend_test` | skip | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/array_map_foreach_optimization_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/array_map_foreach_optimization_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/blacklist-win32.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/blacklist-win32.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.blacklist_filename={PWD}/opcache-*.blacklist`, `opcache.file_update_protection=0`, `opcache.file_cache_only=0` | skip | missing-capability | missing-capability |
| [tests/blacklist.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/blacklist.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.blacklist_filename={PWD}/opcache-*.blacklist`, `opcache.file_update_protection=0`, `opcache.file_cache_only=0`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/bool_not_cv.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bool_not_cv.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [tests/bu69838.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bu69838.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.log_verbosity_level=2`, `opcache.interned_strings_buffer=8` | pass | missing-capability | missing-capability |
| [tests/bug64353.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug64353.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug64482.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug64482.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug65510.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug65510.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug65559.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug65559.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=2` | pass | missing-capability | missing-capability |
| [tests/bug65665.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug65665.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug65845.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug65845.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug65915.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug65915.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [tests/bug66176.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug66176.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug66251.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug66251.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug66334.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug66334.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug66338.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug66338.phpt) | `opcache.enable=0` | pass | missing-capability | missing-capability |
| [tests/bug66440.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug66440.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug66461.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug66461.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.log_verbosity_level=1`, `opcache.file_update_protection=0`, `opcache.interned_strings_buffer=0` | pass | missing-capability | missing-capability |
| [tests/bug66474.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug66474.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug67215.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug67215.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug68104.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug68104.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug69038.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug69038.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug69125.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug69125.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug69159.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug69159.phpt) | `opcache.enable=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug69281.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug69281.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.validate_timestamps=0`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [tests/bug69549.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug69549.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug69688.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug69688.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.fast_shutdown=1` | pass | missing-capability | missing-capability |
| [tests/bug70111.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug70111.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug70207.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug70207.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug70237.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug70237.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug70423.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug70423.phpt) | `opcache.enabled=1`, `opcache.enable_cli=1`, `opcache.log_verbosity_level=2`, `opcache.interned_strings_buffer=8` | pass | missing-capability | missing-capability |
| [tests/bug71127.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug71127.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7FFFBFFF` | pass | missing-capability | missing-capability |
| [tests/bug71443.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug71443.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache="{TMP}"`, `opcache.file_cache_only=1` | pass | missing-capability | missing-capability |
| [tests/bug71843.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug71843.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7FFFBFFF` | pass | missing-capability | missing-capability |
| [tests/bug72014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug72014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug73402.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug73402.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug73583.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug73583.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x4ff`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug74019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug74019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug74152.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug74152.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug74431.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug74431.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7fffffff` | pass | missing-capability | missing-capability |
| [tests/bug74456.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug74456.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug74596.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug74596.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.validate_timestamps=0`, `opcache.file_cache_only=0`, `opcache.revalidate_path=1` | pass | missing-capability | missing-capability |
| [tests/bug74663.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug74663.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.enable_file_override=1`, `opcache.validate_timestamps=1`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/bug74980.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug74980.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/bug75230.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75230.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug75357.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75357.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug75370.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75370.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug75556.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75556.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug75681.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75681.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug75687.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75687.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug75698.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75698.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug75969.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug75969.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug76094.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76094.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug76275.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76275.phpt) | `opcache.enabled=1`, `opcache.enable_cli=1`, `opcache.file_cache="{TMP}"` | pass | missing-capability | missing-capability |
| [tests/bug76337.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76337.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/bug76446.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76446.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug76463.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76463.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug76466.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76466.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug76477.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76477.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug76711.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76711.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug76796.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug76796.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug77092.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug77092.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug77215.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug77215.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug77266.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug77266.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug77275.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug77275.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug77434.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug77434.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug78014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78014.inc` | pass | missing-capability | missing-capability |
| [tests/bug78175.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78175.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78175.inc` | pass | missing-capability | missing-capability |
| [tests/bug78175_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78175_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78175_2.inc` | pass | missing-capability | missing-capability |
| [tests/bug78185.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78185.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_cache={PWD}`, `opcache.file_cache_only=1`, `opcache.jit=0` | pass | missing-capability | missing-capability |
| [tests/bug78189.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78189.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_cache="{TMP}"`, `opcache.file_cache_only=1`, `opcache.jit=0` | skip | missing-capability | missing-capability |
| [tests/bug78376.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78376.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78376.inc` | pass | missing-capability | missing-capability |
| [tests/bug78429.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78429.phpt) | `opcache.enable_cli=0` | pass | missing-capability | missing-capability |
| [tests/bug78937_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78937_1.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78937.inc` | pass | missing-capability | missing-capability |
| [tests/bug78937_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78937_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78937.inc` | pass | missing-capability | missing-capability |
| [tests/bug78937_3.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78937_3.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78937.inc` | pass | missing-capability | missing-capability |
| [tests/bug78937_4.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78937_4.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78937.inc` | pass | missing-capability | missing-capability |
| [tests/bug78937_5.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78937_5.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78937.inc` | pass | missing-capability | missing-capability |
| [tests/bug78937_6.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug78937_6.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_bug78937.inc` | pass | missing-capability | missing-capability |
| [tests/bug79412.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug79412.phpt) | `opcache.enable=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug79535.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug79535.phpt) | `opcache.optimization_level=0x000000a0` | pass | missing-capability | missing-capability |
| [tests/bug79665.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug79665.phpt) | `opcache.max_wasted_percentage=60`, `opcache.memory_consumption=7`, `opcache.max_accelerated_files=10`, `opcache.log_verbosity_level=2` | pass | missing-capability | missing-capability |
| [tests/bug80900.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug80900.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/bug81272.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug81272.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/bug81607.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/bug81607.phpt) | `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/compact_literals.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/compact_literals.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/ct_eval_frameless_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/ct_eval_frameless_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/ct_eval_frameless_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/ct_eval_frameless_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/dump_property_hooks.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/dump_property_hooks.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/fe_fetch_dce.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/fe_fetch_dce.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/file_cache_error.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/file_cache_error.phpt) | `opcache.enable_cli=1`, `opcache.file_cache="{TMP}"`, `opcache.log_verbosity_level=2`, `opcache.interned_strings_buffer=8` | skip | missing-capability | missing-capability |
| [tests/func_info.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/func_info.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/get_configuration_matches_ini.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/get_configuration_matches_ini.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0` | pass | missing-capability | missing-capability |
| [tests/gh10405.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh10405.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_user.inc`, `opcache.preload_user={ENV:TEST_NON_ROOT_USER}`, `opcache.log_verbosity_level=2` | skip | missing-capability | missing-capability |
| [tests/gh10914.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh10914.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.protect_memory=1`, `opcache.preload={PWD}/preload_gh10914.inc` | pass | missing-capability | missing-capability |
| [tests/gh11715.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh11715.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.interned_strings_buffer=16` | pass | missing-capability | missing-capability |
| [tests/gh13433/gh13433.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh13433/gh13433.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/gh13712.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh13712.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh13817.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh13817.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x4069`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh15021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh15021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/gh15021_preload.inc` | pass | missing-capability | missing-capability |
| [tests/gh16186_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh16186_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=0234`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/gh16186_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh16186_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=0214`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/gh16577.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh16577.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/gh16577.inc` | pass | missing-capability | missing-capability |
| [tests/gh16979_check_file_cache_function.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh16979_check_file_cache_function.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=disable`, `opcache.file_cache="{PWD}/gh16979_cache"`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/gh17106.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh17106.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/gh17422/006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh17422/006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache="{TMP}"`, `opcache.file_cache_only=1`, `opcache.record_warnings=1` | pass | missing-capability | missing-capability |
| [tests/gh18050.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh18050.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/gh18534.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh18534.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/gh18534_preload.inc` | pass | missing-capability | missing-capability |
| [tests/gh18567.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh18567.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/preload_gh18567.inc` | pass | missing-capability | missing-capability |
| [tests/gh18639.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh18639.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.jit_buffer_size=16M`, `opcache.preload={PWD}/preload_gh18567.inc` | pass | missing-capability | missing-capability |
| [tests/gh18985.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh18985.phpt) | `opcache.enable_cli=1`, `opcache.opt_debug_level=0x40010000` | xfail | missing-capability | missing-capability |
| [tests/gh19867.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh19867.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/gh19984.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh19984.phpt) | `opcache.enable_cli=1`, `opcache.record_warnings=1` | pass | missing-capability | missing-capability |
| [tests/gh20628_borked_live_range_calc.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh20628_borked_live_range_calc.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh21052.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh21052.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache="{TMP}"`, `opcache.preload={PWD}/gh21052_a.inc` | pass | missing-capability | missing-capability |
| [tests/gh21227.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh21227.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh21691.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh21691.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh21770.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh21770.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_gh21770.inc` | pass | missing-capability | missing-capability |
| [tests/gh22071.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh22071.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1205`, `opcache.jit_buffer_size=16M` | pass | missing-capability | missing-capability |
| [tests/gh23626.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh23626.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/gh24218.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh24218.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=0x60` | pass | missing-capability | missing-capability |
| [tests/gh24319_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh24319_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=disable`, `opcache.jit_buffer_size=0`, `opcache.file_update_protection=0`, `opcache.validate_timestamps=0`, `opcache.revalidate_path=0`, `opcache.protect_memory=0`, `opcache.memory_consumption=256`, `opcache.interned_strings_buffer=32`, `opcache.max_accelerated_files=100000`, `opcache.max_wasted_percentage=50` | pass | missing-capability | missing-capability |
| [tests/gh24319_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh24319_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=disable`, `opcache.jit_buffer_size=0`, `opcache.file_update_protection=0`, `opcache.validate_timestamps=0`, `opcache.revalidate_path=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/gh24577.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh24577.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.interned_strings_buffer=8`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/gh24701.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh24701.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_gh24701.inc` | pass | missing-capability | missing-capability |
| [tests/gh24745.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh24745.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache="{TMP}"`, `opcache.file_cache_only=1` | pass | missing-capability | missing-capability |
| [tests/gh25756.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh25756.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh8063-001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh8063-001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.record_warnings=0` | pass | missing-capability | missing-capability |
| [tests/gh8063-002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh8063-002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.record_warnings=1` | pass | missing-capability | missing-capability |
| [tests/gh8063-003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh8063-003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.record_warnings=0` | pass | missing-capability | missing-capability |
| [tests/gh8133.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh8133.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/gh8133.inc` | pass | missing-capability | missing-capability |
| [tests/gh8739.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh8739.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh8846.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh8846.phpt) | `opcache.validate_timestamps=1`, `opcache.revalidate_freq=0` | pass | missing-capability | missing-capability |
| [tests/gh9164.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh9164.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh9259_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh9259_001.phpt) | `opcache.interned_strings_buffer=131072`, `opcache.log_verbosity_level=2`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh9259_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh9259_002.phpt) | `opcache.interned_strings_buffer=-1`, `opcache.log_verbosity_level=2`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh9259_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh9259_003.phpt) | `opcache.interned_strings_buffer=500`, `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/gh9968.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/gh9968.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/gh9968-1.inc` | pass | missing-capability | missing-capability |
| [tests/internal_func_info_static_method.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/internal_func_info_static_method.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/invalid_new_dce.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/invalid_new_dce.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/is_identical_nothrow_recursive_array.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/is_identical_nothrow_recursive_array.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/is_script_cached.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/is_script_cached.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.validate_timestamps=1`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [tests/issue0057.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/issue0057.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/issue0079.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/issue0079.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/issue0115.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/issue0115.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/issue0128.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/issue0128.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/issue0140.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/issue0140.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.revalidate_freq=0`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/issue0149.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/issue0149.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/issue0183.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/issue0183.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/jit/add_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/add_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/add_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/add_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/add_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/add_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/add_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/add_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/add_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/add_array_element_float_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_array_element_float_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_array_element_null_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_array_element_null_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/add_array_unpack_packed.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/add_array_unpack_packed.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/and_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/and_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/and_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/and_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/and_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/and_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/and_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/and_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/array_elem_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/array_elem_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/array_key_exists_float_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/array_key_exists_float_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/array_key_exists_null_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/array_key_exists_null_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_018.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_018.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_020.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_020.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_022.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_023.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_024.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_024.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_025.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_025.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_026.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_026.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_027.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_027.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_028.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_028.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_029.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_029.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_030.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_030.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_031.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_031.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_032.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_032.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_033.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_033.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_034.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_034.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_035.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_035.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_036.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_036.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_037.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_037.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_038.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_038.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.optimization_level=0 ; disable optimizer to produce ASSIGN with result` | pass | missing-capability | missing-capability |
| [tests/jit/assign_039.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_039.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/assign_040.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_040.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_041.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_041.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/assign_042.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_042.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_043.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_043.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/assign_044.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_044.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_045.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_045.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_046.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_046.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/assign_047.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_047.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/assign_048.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_048.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.optimization_level=0x7FFEBFFF` | pass | pass | fail |
| [tests/jit/assign_049.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_049.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_050.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_050.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_051.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_051.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | fail | fail |
| [tests/jit/assign_052.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_052.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_053.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_053.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/assign_054.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_054.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/assign_055.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_055.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/assign_056.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_056.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/assign_dim_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [tests/jit/assign_dim_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_dim_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [tests/jit/assign_dim_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_dim_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_dim_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | pass |
| [tests/jit/assign_dim_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | pass |
| [tests/jit/assign_dim_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_018.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_018.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_020.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_020.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_022.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_023.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_024.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_024.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_025.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_025.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_026.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_026.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_027.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_027.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_028.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_028.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_float_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_float_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_null_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_null_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_op_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_op_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_op_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_op_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [tests/jit/assign_dim_op_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_dim_op_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_dim_op_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_dim_op_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | pass | pass |
| [tests/jit/assign_dim_op_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | pass | pass |
| [tests/jit/assign_dim_op_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | pass | pass |
| [tests/jit/assign_dim_op_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | pass | pass |
| [tests/jit/assign_dim_op_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_op_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | pass | pass |
| [tests/jit/assign_dim_packed_string_key_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_packed_string_key_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_packed_string_key_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_packed_string_key_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_packed_string_key_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_packed_string_key_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/assign_dim_undef_exception.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_exception.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_dim_undef_op_data_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | fail | fail |
| [tests/jit/assign_dim_undef_op_data_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | fail | fail |
| [tests/jit/assign_dim_undef_op_data_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | fail | fail |
| [tests/jit/assign_dim_undef_op_data_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | fail | fail |
| [tests/jit/assign_dim_undef_op_data_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | pass | fail |
| [tests/jit/assign_dim_undef_op_data_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | fail | fail |
| [tests/jit/assign_dim_undef_op_data_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | fail | fail |
| [tests/jit/assign_dim_undef_op_data_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | skip | missing-capability | missing-capability |
| [tests/jit/assign_dim_undef_op_data_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_dim_undef_op_data_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | fail | fail |
| [tests/jit/assign_obj_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_obj_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | pass | pass |
| [tests/jit/assign_obj_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_obj_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_obj_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=1M` | pass | pass | fail |
| [tests/jit/assign_obj_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=1M` | pass | pass | pass |
| [tests/jit/assign_obj_on_null.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_on_null.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_obj_op_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_op_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_obj_op_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_op_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_obj_op_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_op_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_obj_ref_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_obj_ref_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_op_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_op_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_op_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_op_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_op_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_op_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_op_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_op_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/assign_op_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_op_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/assign_static_prop_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_static_prop_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_static_prop_op_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_static_prop_op_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/assign_typed_ref_reg_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/assign_typed_ref_reg_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/bind_global_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bind_global_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/bind_static.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bind_static.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/bind_static_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bind_static_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/bool_not_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bool_not_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/bool_not_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bool_not_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/bug77857.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug77857.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/bug79888.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug79888.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/bug80426.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80426.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `zend_test` | skip | missing-capability | missing-capability |
| [tests/jit/bug80447.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80447.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/bug80634.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80634.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=function`, `opcache.preload={PWD}/preload_bug80634.inc` | pass | missing-capability | missing-capability |
| [tests/jit/bug80745.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80745.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/bug80782.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80782.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/bug80786.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80786.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/bug80802.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80802.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/bug80839.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80839.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/bug80861.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80861.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/bug80959.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug80959.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/bug81051.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81051.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/bug81225.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81225.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/bug81225_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81225_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/bug81226.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81226.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/bug81249.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81249.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/bug81255.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81255.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/bug81256.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81256.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.preload={PWD}/preload_bug81256.inc` | pass | missing-capability | missing-capability |
| [tests/jit/bug81409.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81409.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/bug81512.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bug81512.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/bw_and_or_fold.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bw_and_or_fold.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/bw_not_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bw_not_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | fail | fail |
| [tests/jit/bw_not_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/bw_not_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/call_chain_exit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/call_chain_exit.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/cast_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cast_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/cast_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cast_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/closure_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/closure_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit_hot_func=2` | pass | missing-capability | missing-capability |
| [tests/jit/cmp_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/cmp_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/cmp_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/cmp_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/cmp_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/cmp_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/cmp_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/cmp_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/cmp_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [tests/jit/cmp_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/cmp_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_hot_func=1`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/concat_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/concat_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/const_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/const_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/copy_tmp_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/copy_tmp_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/copy_tmp_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/copy_tmp_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/count_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/count_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/defined_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/defined_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1235` | pass | missing-capability | missing-capability |
| [tests/jit/fe_reset_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fe_reset_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/fe_reset_undef.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fe_reset_undef.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/fetch_dim_func_arg_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_func_arg_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_func_args_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_func_args_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_is_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_is_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/fetch_dim_is_null_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_is_null_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_is_string_offset_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_is_string_offset_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_is_string_offset_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_is_string_offset_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_is_string_offset_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_is_string_offset_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_is_string_offset_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_is_string_offset_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_is_undef_offset_frees_string.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_is_undef_offset_frees_string.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_r_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_r_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_r_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_r_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_r_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_r_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_r_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_r_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_rw_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_rw_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_rw_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_rw_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/fetch_dim_rw_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_rw_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [tests/jit/fetch_dim_w_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_w_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_w_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_w_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_w_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_w_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_w_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_w_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_dim_w_float_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_w_float_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_dim_w_null_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_dim_w_null_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_list_r_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_list_r_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/fetch_obj_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_obj_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_obj_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_obj_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_obj_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/fetch_obj_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_obj_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_obj_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/fetch_obj_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_obj_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_obj_is_typed_prop.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_obj_is_typed_prop.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_r_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_r_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/fetch_static_prop_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/fetch_static_prop_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/frameless_interrupt_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/frameless_interrupt_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=32M`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/frameless_interrupt_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/frameless_interrupt_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=32M`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/frameless_interrupt_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/frameless_interrupt_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=32M`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/function_vm_interrupt_enter_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/function_vm_interrupt_enter_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1201`, `opcache.jit_buffer_size=64M`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/gh10271.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh10271.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_hot_loop=1` | pass | pass | pass |
| [tests/jit/gh10635.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh10635.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/gh11917.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh11917.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12262.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12262.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_hot_func=2` | pass | pass | pass |
| [tests/jit/gh12380.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12380.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh12382.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12382.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12428.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12428.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12482.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12482.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_hot_func=2` | pass | pass | pass |
| [tests/jit/gh12509.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12509.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12512.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12512.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12512_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12512_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12527.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12527.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12585.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12585.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1`, `opcache.jit=1152` | pass | pass | fail |
| [tests/jit/gh12723-A.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12723-A.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12723-B.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12723-B.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh12747.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12747.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | fail |
| [tests/jit/gh12748.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12748.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | fail |
| [tests/jit/gh12812.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh12812.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh13232.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh13232.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=disable`, `opcache.jit_debug=0xfffff` | pass | pass | pass |
| [tests/jit/gh13400.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh13400.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=16M`, `opcache.jit_hot_func=1` | skip | missing-capability | missing-capability |
| [tests/jit/gh13772.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh13772.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/gh14082.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh14082.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1235`, `opcache.jit_buffer_size=16M`, `opcache.preload={PWD}/preload_gh14082.inc` | pass | missing-capability | missing-capability |
| [tests/jit/gh14267_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh14267_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=off`, `opcache.jit_buffer_size=32M` | pass | missing-capability | missing-capability |
| [tests/jit/gh14267_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh14267_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=disable`, `opcache.jit_buffer_size=32M` | pass | missing-capability | missing-capability |
| [tests/jit/gh15101.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15101.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh15490.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15490.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.preload={PWD}/gh15490.inc`, `opcache.jit=1235` | pass | missing-capability | missing-capability |
| [tests/jit/gh15652.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15652.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=1M`, `opcache.jit_hot_func=2` | pass | pass | pass |
| [tests/jit/gh15657.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15657.phpt) | `opcache.jit_buffer_size=64M`, `opcache.jit=1101` | pass | missing-capability | missing-capability |
| [tests/jit/gh15658.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15658.phpt) | `opcache.jit=0101`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh15666.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15666.phpt) | `opcache.jit=1201`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh15821.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15821.phpt) | `opcache.jit=1203`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh15834.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15834.phpt) | `opcache.jit=1111` | pass | missing-capability | missing-capability |
| [tests/jit/gh15903.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15903.phpt) | `opcache.jit=1002`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh15909.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15909.phpt) | `opcache.jit=1001`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh15973.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15973.phpt) | `opcache.jit=1215`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh15981.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh15981.phpt) | `opcache.jit=1111` | pass | missing-capability | missing-capability |
| [tests/jit/gh16009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16009.phpt) | `opcache.jit=1012` | pass | missing-capability | missing-capability |
| [tests/jit/gh16355.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16355.phpt) | `opcache.jit=1203`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh16358.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16358.phpt) | `opcache.jit=1214`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh16393.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16393.phpt) | `opcache.jit=1215`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh16499.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16499.phpt) | `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh16572.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16572.phpt) | `opcache.jit=1215` | pass | missing-capability | missing-capability |
| [tests/jit/gh16770.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16770.phpt) | `opcache.jit=1254`, `opcache.jit_hot_loop=1`, `opcache.jit_buffer_size=32M` | pass | missing-capability | missing-capability |
| [tests/jit/gh16821.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16821.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh16829.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16829.phpt) | `opcache.jit_buffer_size=32M` | pass | missing-capability | missing-capability |
| [tests/jit/gh16879.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16879.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=32M`, `opcache.jit=1235`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh16984.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh16984.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=32M`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh17140_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17140_1.phpt) | `opcache.jit=1254`, `opcache.jit_buffer_size=32M`, `opcache.jit_hot_func=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh17140_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17140_2.phpt) | `opcache.jit=1254`, `opcache.jit_buffer_size=32M`, `opcache.jit_hot_func=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh17190.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17190.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=32M`, `opcache.jit=1254`, `opcache.jit_hot_func=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh17246.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17246.phpt) | `opcache.protect_memory=1`, `opcache.jit_buffer_size=32M`, `opcache.jit=1254` | pass | missing-capability | missing-capability |
| [tests/jit/gh17257.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17257.phpt) | `opcache.jit_buffer_size=32M`, `opcache.jit=1254`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh17307.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17307.phpt) | `opcache.jit=1254`, `opcache.jit_hot_func=1`, `opcache.jit_buffer_size=32M`, `debug_zval_dump` | pass | missing-capability | missing-capability |
| [tests/jit/gh17428.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17428.phpt) | `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/gh17577.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17577.phpt) | `opcache.jit_buffer_size=16M`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh17626.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17626.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=16M`, `opcache.jit_hot_func=2`, `opcache.jit_hot_loop=255`, `opcache.jit_hot_return=255`, `opcache.jit_hot_side_exit=255`, `opcache.jit_max_root_traces=2` | pass | missing-capability | missing-capability |
| [tests/jit/gh17626_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17626_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=16M`, `opcache.jit_hot_func=2`, `opcache.jit_hot_loop=255`, `opcache.jit_hot_return=255`, `opcache.jit_hot_side_exit=255`, `opcache.jit_max_root_traces=2` | pass | missing-capability | missing-capability |
| [tests/jit/gh17654.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17654.phpt) | `opcache.jit=1214`, `opcache.jit_buffer_size=16M` | pass | missing-capability | missing-capability |
| [tests/jit/gh17727.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17727.phpt) | `opcache.jit=1254` | pass | missing-capability | missing-capability |
| [tests/jit/gh17747.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17747.phpt) | `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh17966.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh17966.phpt) | `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/gh18037.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18037.phpt) | `opcache.jit=1201` | pass | missing-capability | missing-capability |
| [tests/jit/gh18113.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18113.phpt) | `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/gh18136.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18136.phpt) | `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_func=4`, `opcache.jit_hot_loop=4` | pass | missing-capability | missing-capability |
| [tests/jit/gh18294.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18294.phpt) | `opcache.jit=1152`, `opcache.jit_hot_func=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh18847.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18847.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=8M` | pass | missing-capability | missing-capability |
| [tests/jit/gh18898_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18898_1.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1235`, `opcache.jit_buffer_size=16M`, `opcache.preload={PWD}/../gh18534_preload.inc` | pass | missing-capability | missing-capability |
| [tests/jit/gh18898_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18898_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1233`, `opcache.jit_buffer_size=16M`, `opcache.preload={PWD}/../gh18534_preload.inc` | pass | missing-capability | missing-capability |
| [tests/jit/gh18899.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh18899.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1205`, `opcache.jit_buffer_size=8M` | pass | missing-capability | missing-capability |
| [tests/jit/gh19486.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh19486.phpt) | `opcache.jit_blacklist_root_trace=1`, `opcache.jit_blacklist_side_trace=1` | pass | pass | fail |
| [tests/jit/gh19831_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh19831_001.phpt) | `opcache.jit=1203` | pass | pass | pass |
| [tests/jit/gh19831_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh19831_002.phpt) | `opcache.jit=1203` | pass | pass | pass |
| [tests/jit/gh20818.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh20818.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=1M` | pass | pass | pass |
| [tests/jit/gh20838.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh20838.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_loop=61`, `opcache.jit_hot_func=127`, `opcache.jit_hot_return=8`, `opcache.jit_hot_side_exit=8` | pass | missing-capability | missing-capability |
| [tests/jit/gh20880.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh20880.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/gh20890.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh20890.phpt) | `opcache.jit=1251` | pass | missing-capability | missing-capability |
| [tests/jit/gh21006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1` | pass | pass | fail |
| [tests/jit/gh21158.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21158.phpt) | `opcache.jit=1254` | pass | missing-capability | missing-capability |
| [tests/jit/gh21264-1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21264-1.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh21264-2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21264-2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh21267.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21267.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_loop=0`, `opcache.jit_hot_func=2`, `opcache.jit_hot_return=0`, `opcache.jit_hot_side_exit=1` | pass | pass | pass |
| [tests/jit/gh21267_blacklist.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21267_blacklist.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_loop=0`, `opcache.jit_hot_func=2`, `opcache.jit_hot_return=0`, `opcache.jit_hot_side_exit=1`, `opcache.jit_max_side_traces=0` | pass | pass | pass |
| [tests/jit/gh21368_call_vm.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21368_call_vm.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing`, `opcache.protect_memory=1`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1` | pass | pass | pass |
| [tests/jit/gh21593.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21593.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh21710.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21710.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M` | skip | missing-capability | missing-capability |
| [tests/jit/gh21746.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh21746.phpt) | `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh22158.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh22158.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=32M`, `opcache.jit_max_polymorphic_calls=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/gh22443.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh22443.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_max_polymorphic_calls=0` | pass | missing-capability | missing-capability |
| [tests/jit/gh22857.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh22857.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=1205`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh22857_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh22857_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=1205`, `opcache.jit_hot_func=1` | pass | pass | pass |
| [tests/jit/gh22915.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh22915.phpt) | `opcache.jit_max_side_traces=0`, `opcache.jit_blacklist_side_trace=0` | pass | missing-capability | missing-capability |
| [tests/jit/gh23572.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23572.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=16M`, `opcache.jit_hot_func=2`, `opcache.jit_hot_loop=255`, `opcache.jit_hot_return=255`, `opcache.jit_hot_side_exit=255` | pass | missing-capability | missing-capability |
| [tests/jit/gh23572_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23572_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=16M`, `opcache.jit_hot_func=2`, `opcache.jit_max_polymorphic_calls=0` | pass | missing-capability | missing-capability |
| [tests/jit/gh23572_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23572_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1205`, `opcache.jit_buffer_size=16M` | pass | missing-capability | missing-capability |
| [tests/jit/gh23572_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23572_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1205`, `opcache.jit_buffer_size=16M` | pass | missing-capability | missing-capability |
| [tests/jit/gh23572_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23572_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=16M`, `opcache.jit_hot_func=2` | pass | missing-capability | missing-capability |
| [tests/jit/gh23628_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23628_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=32M`, `opcache.jit_hot_loop=16` | pass | missing-capability | missing-capability |
| [tests/jit/gh23628_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23628_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=32M`, `opcache.jit_hot_loop=16` | pass | missing-capability | missing-capability |
| [tests/jit/gh23628_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23628_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=32M`, `opcache.jit_hot_loop=16` | pass | missing-capability | missing-capability |
| [tests/jit/gh23679.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23679.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh23693.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23693.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh23991.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh23991.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=1235`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh24206.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24206.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh24270_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24270_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh24270_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24270_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_func=1`, `opcache.jit_hot_loop=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh24337.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24337.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing`, `opcache.jit_hot_loop=2`, `opcache.jit_hot_func=2`, `opcache.jit_hot_return=2`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh24386.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24386.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_hot_func=2` | pass | missing-capability | missing-capability |
| [tests/jit/gh24388.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24388.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh24389.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24389.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh24391.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24391.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.optimization_level=0` | pass | missing-capability | missing-capability |
| [tests/jit/gh24396.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24396.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh24397.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24397.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=function`, `opcache.jit_debug=0x1000000` | pass | missing-capability | missing-capability |
| [tests/jit/gh24398.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24398.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=1201` | pass | missing-capability | missing-capability |
| [tests/jit/gh24398_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24398_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh24436.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24436.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh24437.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24437.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh24438.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24438.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1`, `opcache.jit_max_polymorphic_calls=0` | pass | missing-capability | missing-capability |
| [tests/jit/gh24622.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24622.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/gh24988.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh24988.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=function`, `opcache.optimization_level=0` | pass | missing-capability | missing-capability |
| [tests/jit/gh25037.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25037.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=32M`, `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/gh25164.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25164.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh25165.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25165.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=4K`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh25213.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25213.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.memory_consumption=16`, `opcache.interned_strings_buffer=1`, `opcache.max_accelerated_files=20000`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M` | skip | missing-capability | missing-capability |
| [tests/jit/gh25253.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25253.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.interned_strings_buffer=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh25269.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25269.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/gh25304.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25304.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/gh25359.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh25359.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8030-001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8030-001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8030-002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8030-002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1`, `opcache.preload={PWD}/gh8461-007.inc` | pass | missing-capability | missing-capability |
| [tests/jit/gh8461-008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8461-008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8591-001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8591-001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8591-002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8591-002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8591-003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8591-003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8591-004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8591-004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8591-005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8591-005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/gh8591-006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8591-006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1255`, `opcache.file_update_protection=0`, `opcache.revalidate_freq=0`, `opcache.protect_memory=1`, `opcache.preload={PWD}/gh8591-006.inc` | pass | missing-capability | missing-capability |
| [tests/jit/gh8847.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8847.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/gh8863.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh8863.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/gh9011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/gh9011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/hot_func_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/hot_func_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/hot_func_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/hot_func_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_hot_func=2` | pass | missing-capability | missing-capability |
| [tests/jit/icall_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/icall_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/identical_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/identical_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/identical_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/identical_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/identical_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/identical_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/identical_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/identical_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/ignored_opcodes.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ignored_opcodes.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/inc_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_018.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_018.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_020.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_020.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_022.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/inc_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_023.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/inc_024.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_024.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/inc_025.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_025.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/inc_obj_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_obj_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/inc_obj_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_obj_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/inc_obj_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_obj_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/inc_obj_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_obj_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/inc_obj_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_obj_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/inc_obj_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/inc_obj_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/ini_leading_zero.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ini_leading_zero.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=0205` | pass | missing-capability | missing-capability |
| [tests/jit/init_array_float_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/init_array_float_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/init_fcall_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/init_fcall_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/init_fcall_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/init_fcall_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_max_polymorphic_calls=0` | pass | pass | pass |
| [tests/jit/init_fcall_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/init_fcall_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_max_polymorphic_calls=0`, `opcache.jit=tracing`, `opcache.jit_hot_loop=64`, `opcache.jit_hot_func=127`, `opcache.jit_hot_return=8`, `opcache.jit_hot_side_exit=8` | pass | missing-capability | missing-capability |
| [tests/jit/init_fcall_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/init_fcall_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/jit/init_static_method_call_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/init_static_method_call_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/jit/init_static_method_call_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/init_static_method_call_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1` | pass | missing-capability | missing-capability |
| [tests/jit/isset_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/isset_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/isset_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/isset_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/isset_isempty_dim_obj_null_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/isset_isempty_dim_obj_null_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/isset_isempty_dim_obj_resource_key.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/isset_isempty_dim_obj_resource_key.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/jmpz_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/jmpz_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/jmpz_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/jmpz_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/jmpz_ex_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/jmpz_ex_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/loop_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/loop_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/loop_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/loop_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_hot_func=2`, `opcache.jit_hot_loop=2`, `opcache.jit_hot_side_exit=0` | pass | missing-capability | missing-capability |
| [tests/jit/loop_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/loop_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/loop_vm_interrupt_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/loop_vm_interrupt_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_loop=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/match_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/match_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/match_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/match_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/match_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/match_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/method_call_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/method_call_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/mod_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/mod_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/mod_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/mod_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/mod_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/mod_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/mod_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/mod_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mod_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/mul_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/mul_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/mul_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/mul_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/mul_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/mul_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/mul_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/mul_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/mul_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/mul_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/mul_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/nan_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/nan_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | pass |
| [tests/jit/nan_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/nan_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | fail | fail |
| [tests/jit/nan_bool_cast.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/nan_bool_cast.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/nan_to_bool_exception.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/nan_to_bool_exception.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1205` | pass | missing-capability | missing-capability |
| [tests/jit/not_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/not_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/not_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/not_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/not_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/not_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/noval_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/noval_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/opcache_jit_blacklist.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/opcache_jit_blacklist.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/or_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/or_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/or_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/or_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/oss-fuzz-64727.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/oss-fuzz-64727.phpt) | `opcache.enable_cli=1`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/oss-fuzz-65498.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/oss-fuzz-65498.phpt) | `opcache.enable_cli=1`, `opcache.jit_buffer_size=64M`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/preload_restart_function_jit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/preload_restart_function_jit.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=disable`, `opcache.jit_buffer_size=16M` | skip | missing-capability | missing-capability |
| [tests/jit/preload_restart_hot_counters.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/preload_restart_hot_counters.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=1235`, `opcache.jit_buffer_size=16M` | skip | missing-capability | missing-capability |
| [tests/jit/qm_assign_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/qm_assign_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/qm_assign_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/qm_assign_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/qm_assign_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/qm_assign_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/qm_assign_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/qm_assign_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=1M` | pass | pass | pass |
| [tests/jit/qm_assign_undef_exception.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/qm_assign_undef_exception.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/readonly_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/readonly_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/readonly_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/readonly_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/readonly_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/readonly_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/readonly_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/readonly_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/readonly_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | pass | pass |
| [tests/jit/recursive_wrong_args.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/recursive_wrong_args.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/recv_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/recv_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/recv_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/recv_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/recv_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/recv_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/recv_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/recv_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/recv_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/recv_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/reg_alloc_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/reg_alloc_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/reg_alloc_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/reg_alloc_003_32bits.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_003_32bits.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | skip | missing-capability | missing-capability |
| [tests/jit/reg_alloc_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1`, `opcache.jit=tracing`, `opcache.jit_hot_func=1` | pass | missing-capability | missing-capability |
| [tests/jit/reg_alloc_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_018.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_018.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/reg_alloc_019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_020.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_020.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_022.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/reg_alloc_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/reg_alloc_023.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/ret_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ret_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/ret_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ret_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/ret_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ret_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/ret_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ret_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/rope_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/rope_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/rope_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/rope_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/send_ref_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/send_ref_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/send_val_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/send_val_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/send_val_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/send_val_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/send_var_ex_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/send_var_ex_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/send_var_ex_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/send_var_ex_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/shift_left_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/shift_left_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/shift_left_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/shift_left_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/shift_right_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/shift_right_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/shift_right_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/shift_right_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/shift_right_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/shift_right_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/shift_right_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/shift_right_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | pass | fail |
| [tests/jit/str_repeat_refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/str_repeat_refcount.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1205`, `opcache.jit_buffer_size=32M` | pass | missing-capability | missing-capability |
| [tests/jit/sub_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/sub_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/switch_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/switch_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | fail | fail |
| [tests/jit/switch_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/switch_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1` | pass | missing-capability | missing-capability |
| [tests/jit/switch_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/switch_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function` | pass | missing-capability | missing-capability |
| [tests/jit/switch_jumptable.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/switch_jumptable.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/tailcall_vm_interrupt_opline_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/tailcall_vm_interrupt_opline_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_func=1`, `opcache.jit_hot_loop=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/tailcall_vm_interrupt_opline_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/tailcall_vm_interrupt_opline_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=1201`, `opcache.jit_buffer_size=64M`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/trace_vm_interrupt_jmp_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/trace_vm_interrupt_jmp_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing`, `opcache.jit_buffer_size=64M`, `opcache.jit_hot_func=1`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/jit/trampoline_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/trampoline_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/trampoline_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/trampoline_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=tracing` | pass | missing-capability | missing-capability |
| [tests/jit/type_check_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/type_check_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/ucall_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ucall_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/ucall_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ucall_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/ucall_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ucall_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/ucall_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/ucall_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/undef_to_typed_ref.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/undef_to_typed_ref.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | fail |
| [tests/jit/unreachable_block.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/unreachable_block.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.protect_memory=1` | pass | missing-capability | missing-capability |
| [tests/jit/verify_return_undef.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/verify_return_undef.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | pass | pass |
| [tests/jit/xor_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/xor_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/xor_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/xor_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/xor_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/xor_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/jit/xor_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/xor_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit/xor_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit/xor_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit=function`, `opcache.jit_buffer_size=64M` | pass | missing-capability | missing-capability |
| [tests/jit_warning_with_zero_buffer.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jit_warning_with_zero_buffer.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=tracing`, `opcache.jit_buffer_size=0`, `opcache.log_verbosity_level=2` | pass | missing-capability | missing-capability |
| [tests/jmp_elim_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/jmp_elim_004.phpt) | `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/leak_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/leak_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache_only=0` | pass | missing-capability | missing-capability |
| [tests/log_verbosity_bug.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/log_verbosity_bug.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=1`, `opcache.log_verbosity_level=-1` | pass | missing-capability | missing-capability |
| [tests/match/001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/match/001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/match/002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/match/002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/match/003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/match/003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/match/004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/match/004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/match/005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/match/005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/named_parameter_new.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/named_parameter_new.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/nodiscard_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/nodiscard_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/opcache_enable_noop_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opcache_enable_noop_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/opcache_enable_noop_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opcache_enable_noop_002.phpt) | `opcache.enable=0`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/opcache_invalidate_deleted_file.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opcache_invalidate_deleted_file.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.validate_timestamps=0` | pass | missing-capability | missing-capability |
| [tests/opt/add_sub_zero_signed_zero.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/add_sub_zero_signed_zero.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/add_sub_zero_signed_zero_opt.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/add_sub_zero_signed_zero_opt.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/assign_dim_op_result_type.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/assign_dim_op_result_type.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x400000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/assign_obj_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/assign_obj_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/assign_obj_op_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/assign_obj_op_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/assign_op_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/assign_op_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/assign_op_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/assign_op_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/block_pass_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/block_pass_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/block_pass_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/block_pass_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/block_pass_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/block_pass_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/block_pass_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/block_pass_fast_call_op2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/block_pass_fast_call_op2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/opt/call_graph_stack_overflow.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/call_graph_stack_overflow.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7FFEBFFF` | pass | missing-capability | missing-capability |
| [tests/opt/coalesce.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/coalesce.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/coalesce_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/coalesce_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/dce_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/dce_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_018.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_018.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_020.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_020.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_022.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_023.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_024.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_024.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_025.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_025.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_026.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_026.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_027.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_027.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_028.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_028.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/dce_029.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/dce_029.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0`, `opcache.jit=disable` | pass | missing-capability | missing-capability |
| [tests/opt/escape_analysis_array_access.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/escape_analysis_array_access.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/fe_fetch_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/fe_fetch_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/fetch_dim_func_arg_unused_chain.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/fetch_dim_func_arg_unused_chain.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/gh10008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh10008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/opt/gh10801.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh10801.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0xe0` | pass | missing-capability | missing-capability |
| [tests/opt/gh11170.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh11170.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x400000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/gh11245_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh11245_1.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7FFFBFFF`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/gh11245_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh11245_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7FFFBFFF`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/gh14873.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh14873.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7FFEBFFF`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/gh18107_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh18107_1.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x10`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/gh18107_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh18107_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x10`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/gh19792.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh19792.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/opt/gh21972.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh21972.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/gh23644.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh23644.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/gh24063.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh24063.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/gh25061.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh25061.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/gh25449.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/gh25449.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/opt/inference_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/inference_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/inference_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/inference_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_018.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_018.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_020.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_020.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_022.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_023.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_024.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_024.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/inference_frameless.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inference_frameless.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/inline_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/inline_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/isset_var_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/isset_var_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/jmp_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/jmp_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/jmp_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/jmp_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/match_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/match_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/match_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/match_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/match_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/match_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/nullsafe_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/nullsafe_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/opt/nullsafe_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/nullsafe_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x200000` | pass | missing-capability | missing-capability |
| [tests/opt/oss_fuzz_546798343.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/oss_fuzz_546798343.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/opt/prop_types.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/prop_types.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x200000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_014.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_014.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_015.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_015.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_016.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_016.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_017.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_018.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_018.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_019.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_019.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_020.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_020.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_021.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_021.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_022.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_023.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_024.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_024.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_025.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_025.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_026.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_026.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_027.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_027.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_028.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_028.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_029.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_029.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_030.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_030.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_031.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_031.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_032.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_032.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_033.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_033.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_034.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_034.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/sccp_035.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_035.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/sccp_036.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_036.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/sccp_037.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_037.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/sccp_038.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_038.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/sccp_039.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_039.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/sccp_040.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_040.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | fail | fail |
| [tests/opt/sccp_041.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_041.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | pass |
| [tests/opt/sccp_array_unpack_partial.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_array_unpack_partial.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.jit=0` | pass | missing-capability | missing-capability |
| [tests/opt/sccp_isset_dim_partial_object.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/sccp_isset_dim_partial_object.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/opt/tmp_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/tmp_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | pass | fail |
| [tests/opt/type_inference_class_consts1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/type_inference_class_consts1.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/type_inference_class_consts2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/type_inference_class_consts2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/type_inference_class_consts3.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/type_inference_class_consts3.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/type_inference_class_consts4.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/type_inference_class_consts4.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/type_inference_final_class.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/type_inference_final_class.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | pass | missing-capability | missing-capability |
| [tests/opt/verify_return_type.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/opt/verify_return_type.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.opt_debug_level=0x20000`, `opcache.preload=` | xfail | missing-capability | missing-capability |
| [tests/optimize_func_calls.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/optimize_func_calls.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/optimize_static_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/optimize_static_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/optimize_static_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/optimize_static_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/optimize_static_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/optimize_static_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/oss-fuzz-472563272.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/oss-fuzz-472563272.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/oss-fuzz-481014628.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/oss-fuzz-481014628.phpt) | `opcache.enable=1`, `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/oss_fuzz_66519.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/oss_fuzz_66519.phpt) | `opcache.enable_cli=1` | pass | missing-capability | missing-capability |
| [tests/parent_type_not_interned.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/parent_type_not_interned.phpt) | `opcache.interned_strings_buffer=0` | pass | pass | pass |
| [tests/phi_remove_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/phi_remove_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/phi_remove_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/phi_remove_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/pipe_optimizations.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/pipe_optimizations.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/preload_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_undef_const.inc` | pass | missing-capability | missing-capability |
| [tests/preload_005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_005.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_globals.inc` | pass | missing-capability | missing-capability |
| [tests/preload_006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_006.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_inheritance_error_ind.inc` | pass | missing-capability | missing-capability |
| [tests/preload_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_007.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_include.inc` | pass | missing-capability | missing-capability |
| [tests/preload_008.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_008.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_009.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_undef_const_2.inc` | pass | missing-capability | missing-capability |
| [tests/preload_010.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_010.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_overwritten_prop_init.inc` | pass | missing-capability | missing-capability |
| [tests/preload_011.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_011.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_variance_ind.inc` | pass | missing-capability | missing-capability |
| [tests/preload_012.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_012.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_const_autoload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_013.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_013.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_nested_function.inc` | pass | missing-capability | missing-capability |
| [tests/preload_bug79114.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_bug79114.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_class_alias.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_class_alias.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_class_alias.inc` | pass | missing-capability | missing-capability |
| [tests/preload_class_alias_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_class_alias_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_class_alias_2.inc` | pass | missing-capability | missing-capability |
| [tests/preload_dynamic_def_removal.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_dynamic_def_removal.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_dynamic_def_removal.inc` | pass | missing-capability | missing-capability |
| [tests/preload_dynamic_function.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_dynamic_function.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_dynamic_function.inc` | pass | missing-capability | missing-capability |
| [tests/preload_early_binding.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_early_binding.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_early_binding.inc` | pass | missing-capability | missing-capability |
| [tests/preload_enum.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_enum.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_enum.inc` | pass | missing-capability | missing-capability |
| [tests/preload_enum_observed.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_enum_observed.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_enum.inc`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/preload_error_handler.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_error_handler.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_error_handler.inc` | pass | missing-capability | missing-capability |
| [tests/preload_gh21059.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_gh21059.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/preload_gh21059.inc` | pass | missing-capability | missing-capability |
| [tests/preload_ind.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_ind.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_ind.inc` | pass | missing-capability | missing-capability |
| [tests/preload_loadable_classes_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_loadable_classes_1.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_loadable_classes_1.inc` | pass | missing-capability | missing-capability |
| [tests/preload_loadable_classes_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_loadable_classes_2.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_loadable_classes_2.inc` | pass | missing-capability | missing-capability |
| [tests/preload_loadable_classes_3.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_loadable_classes_3.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_loadable_classes_3.inc` | pass | missing-capability | missing-capability |
| [tests/preload_method_static_vars.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_method_static_vars.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_method_static_vars.inc` | pass | missing-capability | missing-capability |
| [tests/preload_optimizer.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_optimizer.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/preload_optimizer.inc`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/preload_parse_error.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_parse_error.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_parse_error.inc` | pass | missing-capability | missing-capability |
| [tests/preload_prop_info_table.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_prop_info_table.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_static_var_inheritance.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_static_var_inheritance.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_static_var_inheritance.inc` | pass | missing-capability | missing-capability |
| [tests/preload_trait_alias.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_trait_alias.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | pass | missing-capability | missing-capability |
| [tests/preload_trait_multiple_fixup.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_trait_multiple_fixup.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_trait_multiple_fixup.inc` | pass | missing-capability | missing-capability |
| [tests/preload_trait_static.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_trait_static.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_trait_static.inc` | pass | missing-capability | missing-capability |
| [tests/preload_unresolved_prop_type.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_unresolved_prop_type.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_unresolved_prop_type.inc` | pass | missing-capability | missing-capability |
| [tests/preload_user_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_user_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc`, `opcache.preload_user=php`, `opcache.log_verbosity_level=2` | pass | missing-capability | missing-capability |
| [tests/preload_user_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_user_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_user.inc`, `opcache.preload_user={ENV:TEST_NON_ROOT_USER}`, `opcache.log_verbosity_level=2` | skip | missing-capability | missing-capability |
| [tests/preload_user_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_user_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload_user.inc`, `opcache.preload_user=root`, `opcache.log_verbosity_level=2` | skip | missing-capability | missing-capability |
| [tests/preload_windows.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preload_windows.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1`, `opcache.preload={PWD}/preload.inc` | skip | missing-capability | missing-capability |
| [tests/preloading_no_auto_globals_jit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/preloading_no_auto_globals_jit.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.preload={PWD}/preloading_no_auto_globals_jit.inc` | pass | missing-capability | missing-capability |
| [tests/revalidate_path_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/revalidate_path_01.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.revalidate_path=1` | pass | missing-capability | missing-capability |
| [tests/warning_replay.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/warning_replay.phpt) | `opcache.record_warnings=1` | pass | missing-capability | missing-capability |
| [tests/wrong_inlining_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/wrong_inlining_001.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/wrong_inlining_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/wrong_inlining_002.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/wrong_inlining_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/wrong_inlining_003.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/wrong_inlining_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/wrong_inlining_004.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=-1` | pass | missing-capability | missing-capability |
| [tests/zend_version.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/zend_version.phpt) | `opcache.enable_cli=1`, `opcache.opt_debug_level=0x20000` | pass | missing-capability | missing-capability |
| [tests/zzz_basic_logging.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/opcache/tests/zzz_basic_logging.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0`, `opcache.error_log=`, `opcache.log_verbosity_level=4`, `opcache.huge_code_pages=0`, `opcache.preload=`, `opcache.interned_strings_buffer=8`, `opcache.blacklist_filename=` | pass | missing-capability | missing-capability |

## ext/openssl (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bug79145.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/openssl/tests/bug79145.phpt) | `memory_get_usage` | missing-capability | pass | fail |
| [tests/bug79881.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/openssl/tests/bug79881.phpt) | `memory_get_usage` | missing-capability | pass | fail |

## ext/pcntl (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bug81577_3.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pcntl/tests/bug81577_3.phpt) | `--XLEAK--` | pass | pass | pass |
| [tests/pcntl_signal_dispatch_exception_pending.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pcntl/tests/pcntl_signal_dispatch_exception_pending.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/pcntl_signal_dispatch_exception_pending_user_frame.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pcntl/tests/pcntl_signal_dispatch_exception_pending_user_frame.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/pcre (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bug81243.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pcre/tests/bug81243.phpt) | `memory_get_usage` | pass | pass | pass |
| [tests/gh11374.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pcre/tests/gh11374.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/preg_replace_callback_matches_refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pcre/tests/preg_replace_callback_matches_refcount.phpt) | `debug_zval_dump` | pass | pass | fail |

## ext/pdo (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/pecl_bug_5217.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo/tests/pecl_bug_5217.phpt) | `debug_zval_dump` | skip | skip | skip |

## ext/pdo_firebird (5)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/gh17383.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_firebird/tests/gh17383.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |
| [tests/gh18276.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_firebird/tests/gh18276.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |
| [tests/gh23758.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_firebird/tests/gh23758.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |
| [tests/gh25006.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_firebird/tests/gh25006.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |
| [tests/ghsa-w476-322c-wpvm.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_firebird/tests/ghsa-w476-322c-wpvm.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |

## ext/pdo_odbc (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/autocommit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_odbc/tests/autocommit.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |
| [tests/basic_connection.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_odbc/tests/basic_connection.phpt) | `--XLEAK--` | missing-capability | missing-capability | missing-capability |

## ext/pdo_pgsql (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bug69752.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pdo_pgsql/tests/bug69752.phpt) | `memory_get_usage` | missing-capability | skip | missing-capability |

## ext/pgsql (4)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/gh25760.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pgsql/tests/gh25760.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | missing-capability | missing-capability | missing-capability |
| [tests/gh25772.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pgsql/tests/gh25772.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | missing-capability | missing-capability | missing-capability |
| [tests/gh25802.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pgsql/tests/gh25802.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | missing-capability | missing-capability | missing-capability |
| [tests/gh25825.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/pgsql/tests/gh25825.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0` | missing-capability | missing-capability | missing-capability |

## ext/phar (13)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/024-opcache-win32.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/024-opcache-win32.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache={PWD}/024-file_cache`, `opcache.memory_consumption=64`, `opcache.interned_strings_buffer=8`, `opcache.max_accelerated_files=4000`, `opcache.jit=tracing`, `opcache.revalidate_freq=60`, `opcache.fast_shutdown=1` | skip | missing-capability | missing-capability |
| [tests/bug77432.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/bug77432.phpt) | `opcache.enable=0` | pass | fail | fail |
| [tests/create_new_and_modify.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/create_new_and_modify.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/delete_in_phar.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/delete_in_phar.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/delete_in_phar_confirm.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/delete_in_phar_confirm.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/front.phar.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/front.phar.phpt) | `opcache.validate_timestamps=1` | unsupported | unsupported | unsupported |
| [tests/tar/create_new_and_modify.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/tar/create_new_and_modify.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/tar/delete_in_phar.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/tar/delete_in_phar.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/tar/delete_in_phar_confirm.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/tar/delete_in_phar_confirm.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/tar/tar_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/tar/tar_004.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/zip/create_new_and_modify.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/zip/create_new_and_modify.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/zip/delete_in_phar.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/zip/delete_in_phar.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |
| [tests/zip/delete_in_phar_confirm.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/phar/tests/zip/delete_in_phar_confirm.phpt) | `opcache.validate_timestamps=1` | pass | fail | fail |

## ext/reflection (26)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/005.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/005.phpt) | `opcache.save_comments=1` | pass | pass | pass |
| [tests/009.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/009.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/025.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/025.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionClassConstant_double_construct.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionClassConstant_double_construct.phpt) | `memory_get_usage` | pass | pass | pass |
| [tests/ReflectionClass_getDocComment_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionClass_getDocComment_001.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionConstant_dump.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionConstant_dump.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/ReflectionConstant_getName.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionConstant_getName.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/ReflectionConstant_getValue.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionConstant_getValue.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/ReflectionConstant_isDeprecated.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionConstant_isDeprecated.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/ReflectionFunction_getDocComment.001.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionFunction_getDocComment.001.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionMethod_double_construct_closure.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionMethod_double_construct_closure.phpt) | `memory_get_usage` | pass | pass | fail |
| [tests/ReflectionMethod_getDocComment_basic.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionMethod_getDocComment_basic.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionMethod_getDocComment_property_list.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionMethod_getDocComment_property_list.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionParameter_getDocComment_basic.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionParameter_getDocComment_basic.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionParameter_getDocComment_indented.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionParameter_getDocComment_indented.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionParameter_getDocComment_property_hooks.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionParameter_getDocComment_property_hooks.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionProperty_basic2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionProperty_basic2.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/ReflectionProperty_getDocComment_basic.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/ReflectionProperty_getDocComment_basic.phpt) | `opcache.save_comments=1` | pass | pass | fail |
| [tests/bug36308.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/bug36308.phpt) | `opcache.save_comments=1` | pass | pass | pass |
| [tests/bug64936.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/bug64936.phpt) | `opcache.save_comments=1` | pass | pass | pass |
| [tests/gh15902/ReflectionClass-callable.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/gh15902/ReflectionClass-callable.phpt) | `opcache.enable_cli=0` | pass | pass | fail |
| [tests/gh15902/ReflectionClass-class.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/gh15902/ReflectionClass-class.phpt) | `opcache.enable_cli=0` | pass | pass | fail |
| [tests/gh15902/ReflectionProperty-callable.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/gh15902/ReflectionProperty-callable.phpt) | `opcache.enable_cli=0` | pass | pass | fail |
| [tests/gh15902/ReflectionProperty-class.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/gh15902/ReflectionProperty-class.phpt) | `opcache.enable_cli=0` | pass | pass | fail |
| [tests/internal_property_union_type.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/internal_property_union_type.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/internal_static_property.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/reflection/tests/internal_static_property.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/session (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/session_regenerate_id_fastshutdown.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/session/tests/session_regenerate_id_fastshutdown.phpt) | `opcache.fast_shutdown=1` | pass | pass | pass |

## ext/simplexml (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/libxml_global_state_entity_loader_bypass.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/simplexml/tests/libxml_global_state_entity_loader_bypass.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/simplexml_load_class_constants.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/simplexml/tests/simplexml_load_class_constants.phpt) | `opcache.enable_cli=1` | pass | pass | fail |

## ext/soap (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/bugs/bug75306.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/soap/tests/bugs/bug75306.phpt) | `memory_get_usage` | missing-capability | pass | missing-capability |

## ext/spl (5)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/fixedarray_022.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/spl/tests/fixedarray_022.phpt) | `debug_zval_dump` | pass | fail | fail |
| [tests/fixedarray_023.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/spl/tests/fixedarray_023.phpt) | `debug_zval_dump` | pass | fail | fail |
| [tests/gh15672.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/spl/tests/gh15672.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh15911.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/spl/tests/gh15911.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh8044.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/spl/tests/gh8044.phpt) | `debug_zval_dump` | pass | fail | fail |

## ext/standard (31)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/array/array_product_objects_operation_no_cast.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/array/array_product_objects_operation_no_cast.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/array/array_reduce_accumulator_refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/array/array_reduce_accumulator_refcount.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/array/array_sum_objects_operation_no_cast.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/array/array_sum_objects_operation_no_cast.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/array/bug26458.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/array/bug26458.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/array/bug72369.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/array/bug72369.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/array/gh25746.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/array/gh25746.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/bug79821.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/bug79821.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/file/bug27508.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/file/bug27508.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/file/bug52820.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/file/bug52820.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/file/gh13136.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/file/gh13136.phpt) | `memory_get_usage` | pass | pass | fail |
| [tests/file/stream_enclosed.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/file/stream_enclosed.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/general_functions/bug73973.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/bug73973.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/general_functions/debug_zval_dump_b.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/debug_zval_dump_b.phpt) | `opcache.enable=0`, `debug_zval_dump` | pass | fail | fail |
| [tests/general_functions/debug_zval_dump_b_64bit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/debug_zval_dump_b_64bit.phpt) | `opcache.enable=0`, `debug_zval_dump` | pass | fail | fail |
| [tests/general_functions/debug_zval_dump_gh19801_memory_leak.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/debug_zval_dump_gh19801_memory_leak.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/general_functions/debug_zval_dump_o.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/debug_zval_dump_o.phpt) | `opcache.enable=0`, `debug_zval_dump` | pass | fail | fail |
| [tests/general_functions/debug_zval_dump_refs.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/debug_zval_dump_refs.phpt) | `debug_zval_dump` | pass | fail | fail |
| [tests/general_functions/debug_zval_dump_v.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/debug_zval_dump_v.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/general_functions/gh17211.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/gh17211.phpt) | `zend_test` | skip | missing-capability | missing-capability |
| [tests/general_functions/set_include_path_jit_refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/set_include_path_jit_refcount.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.jit=function`, `opcache.jit_buffer_size=64M`, `opcache.file_update_protection=0` | pass | missing-capability | missing-capability |
| [tests/general_functions/var_dump_stack_limit.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/general_functions/var_dump_stack_limit.phpt) | `debug_zval_dump` | pass | pass | skip |
| [tests/gh10885.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/gh10885.phpt) | `debug_zval_dump` | pass | pass | fail |
| [tests/network/setcookie_option_case_variant_leak.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/network/setcookie_option_case_variant_leak.phpt) | `memory_get_usage` | pass | pass | pass |
| [tests/poll/gh25086.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/poll/gh25086.phpt) | `memory_get_usage` | pass | pass | fail |
| [tests/serialize/bug81142.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/serialize/bug81142.phpt) | `memory_get_usage` | pass | pass | pass |
| [tests/streams/user-stream-dir-open-bailout.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/streams/user-stream-dir-open-bailout.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/streams/user-stream-open-bailout.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/streams/user-stream-open-bailout.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/strings/locale_independent_float_to_string.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/strings/locale_independent_float_to_string.phpt) | `debug_zval_dump` | skip | skip | skip |
| [tests/strings/str_ireplace_oom.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/strings/str_ireplace_oom.phpt) | `memory_get_usage` | pass | fail | fail |
| [tests/strings/strcmp_unterminated.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/strings/strcmp_unterminated.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/url/parse_url_unterminated.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/standard/tests/url/parse_url_unterminated.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/tokenizer (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/token_get_all_TOKEN_PARSE_oom_feedback.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/tokenizer/tests/token_get_all_TOKEN_PARSE_oom_feedback.phpt) | `memory_get_usage` | pass | fail | fail |

## ext/uri (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/zend/internal_api_error_whatwg_invalid_url.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/uri/tests/zend/internal_api_error_whatwg_invalid_url.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend/internal_api_success_parse_url_parsing.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/uri/tests/zend/internal_api_success_parse_url_parsing.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend/internal_api_success_rfc3986_large_port.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/uri/tests/zend/internal_api_success_rfc3986_large_port.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/xmlreader (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/libxml_global_state_entity_loader_bypass.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/xmlreader/tests/libxml_global_state_entity_loader_bypass.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/zend_test (169)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/attribute-deprecated.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/attribute-deprecated.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/attribute-internal-property.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/attribute-internal-property.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/attribute-named-parameter.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/attribute-named-parameter.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/attribute-promotion-parameter-only.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/attribute-promotion-parameter-only.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/attribute-promotion-property-only.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/attribute-promotion-property-only.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/attribute_arguments.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/attribute_arguments.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/attribute_hash_table_leak.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/attribute_hash_table_leak.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/class_constant_deprecated.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/class_constant_deprecated.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/compile_to_ast/basic_ast.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/compile_to_ast/basic_ast.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/compile_to_ast/complicated_class.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/compile_to_ast/complicated_class.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/compile_to_ast/enum.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/compile_to_ast/enum.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/compile_to_ast/namespace.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/compile_to_ast/namespace.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/compile_to_ast/readonly_promoted.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/compile_to_ast/readonly_promoted.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/consumed_args_basic.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/consumed_args_basic.phpt) | `zend_test`, `debug_zval_dump` | pass | missing-capability | missing-capability |
| [tests/consumed_args_ob_start_refcount.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/consumed_args_ob_start_refcount.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/consumed_args_ref_arg.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/consumed_args_ref_arg.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/consumed_args_ref_param_and_ref_arg.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/consumed_args_ref_param_and_ref_arg.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/consumed_args_ref_required.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/consumed_args_ref_required.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/do_operation_not_cast.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/do_operation_not_cast.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/doc_comment_internal_symbols1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/doc_comment_internal_symbols1.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/doc_comment_internal_symbols2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/doc_comment_internal_symbols2.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/execute_internal.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/execute_internal.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/fiber_test_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/fiber_test_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/fiber_test_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/fiber_test_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/fiber_test_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/fiber_test_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/fiber_test_04.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/fiber_test_04.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/fiber_test_05.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/fiber_test_05.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/fiber_test_06.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/fiber_test_06.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/fiber_test_07.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/fiber_test_07.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gen_stub_test_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gen_stub_test_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gen_stub_test_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gen_stub_test_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gen_stub_test_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gen_stub_test_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/get_function_or_method_name_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/get_function_or_method_name_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh10370_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh10370_1.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh10370_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh10370_2.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh10370_3.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh10370_3.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh10370_4.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh10370_4.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh10695_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh10695_1.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh10695_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh10695_2.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh11078.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh11078.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh11423.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh11423.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh13970.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh13970.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh14109.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh14109.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh14741.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh14741.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16230.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16230.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16233.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16233.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16266.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16266.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16294.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16294.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16388.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16388.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16414.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16414.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16514.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16514.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16811.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16811.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16811_observe_all.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16811_observe_all.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh16908.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh16908.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh17408.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh17408.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh17797.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh17797.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh17899.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh17899.phpt) | `opcache.enable_cli=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh19720.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh19720.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh22169.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh22169.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh22175.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh22175.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh24081.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh24081.phpt) | `opcache.jit=disable`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh24523.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh24523.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh24668.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh24668.phpt) | `opcache.jit=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh8575.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh8575.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/gh9871.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/gh9871.phpt) | `opcache.enable_cli=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/hash_fill_packed_nr_elements.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/hash_fill_packed_nr_elements.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/internal-call-internal-static-return.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/internal-call-internal-static-return.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/internal_class_traits.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/internal_class_traits.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/internal_dnf_arguments.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/internal_dnf_arguments.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/internal_magic_call.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/internal_magic_call.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/iterators/double-rewind.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/iterators/double-rewind.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_backtrace_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_backtrace_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_basic_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_basic_01.phpt) | `opcache.optimization_level=0x7FFFBFFF & ~0x0080`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_basic_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_basic_02.phpt) | `opcache.optimization_level=0x7FFFBFFF & ~0x0080`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_basic_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_basic_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_basic_04.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_basic_04.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_basic_05.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_basic_05.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_basic_06.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_basic_06.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_bug81430_1.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_bug81430_1.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_bug81430_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_bug81430_2.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_bug81435.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_bug81435.phpt) | `opcache.optimization_level=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_call_user_func_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_call_user_func_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_call_user_func_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_call_user_func_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_call_user_func_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_call_user_func_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_call_user_func_04.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_call_user_func_04.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_closure_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_closure_01.phpt) | `opcache.optimization_level=0x7FFFBFFF & ~0x0080`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_closure_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_closure_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_closure_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_closure_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_declarations_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_declarations_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_declarations_file_cache.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_declarations_file_cache.phpt) | `opcache.enable_cli=1`, `opcache.file_cache="{TMP}"`, `opcache.file_cache_only=1`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_error_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_error_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_error_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_error_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_error_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_error_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_error_04.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_error_04.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/observer_error_05.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_error_05.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_eval_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_eval_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_exception_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_exception_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_04.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_04.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_05.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_05.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_06.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_06.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_backtrace_crash.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_backtrace_crash.phpt) | `opcache.jit=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_functions_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_functions_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_functions_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_functions_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_fiber_functions_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_fiber_functions_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_frameless.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_frameless.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_generator_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_generator_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_generator_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_generator_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_generator_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_generator_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_generator_04.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_generator_04.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_generator_05.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_generator_05.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_jit_vm_interrupt.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_jit_vm_interrupt.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_update_protection=0`, `opcache.jit_buffer_size=64M`, `opcache.jit=tracing`, `opcache.jit_hot_loop=1`, `opcache.jit_hot_func=1`, `opcache.jit_hot_return=1`, `opcache.jit_hot_side_exit=1`, `opcache.jit_max_polymorphic_calls=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_magic_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_magic_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_opline_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_opline_01.phpt) | `opcache.jit=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_preload.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_preload.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.optimization_level=0x7ffe3fff`, `opcache.preload={PWD}/observer_preload.inc`, `opcache.file_cache=`, `opcache.file_cache_only=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_01.phpt) | `opcache.optimization_level=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_03.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_04.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_04.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_05.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_05.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_06.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_06.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_07.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_07.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_by_ref_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_by_ref_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_by_ref_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_by_ref_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_retval_by_ref_03.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_retval_by_ref_03.phpt) | `opcache.optimization_level=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_shutdown_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_shutdown_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_shutdown_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_shutdown_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_sqlite_create_function.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_sqlite_create_function.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_types_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_types_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_vm_interrupt_tailcall_helper.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_vm_interrupt_tailcall_helper.phpt) | `opcache.jit=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_vm_interrupt_tailcall_return.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_vm_interrupt_tailcall_return.phpt) | `opcache.jit=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/observer_zend_call_function_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/observer_zend_call_function_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/opline_dangling.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/opline_dangling.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/opline_dangling_02.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/opline_dangling_02.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/optimizer_register_pass.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/optimizer_register_pass.phpt) | `opcache.enable=1`, `opcache.enable_cli=1`, `opcache.file_cache=`, `opcache.file_cache_only=0`, `zend_test` | pass | missing-capability | missing-capability |
| [tests/strings_marked_as_utf8.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/strings_marked_as_utf8.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/strings_not_marked_as_utf8.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/strings_not_marked_as_utf8.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/variadic_arguments.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/variadic_arguments.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/existing-non-public-methods.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/existing-non-public-methods.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/existing-private-methods-within-scope.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/existing-private-methods-within-scope.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/existing-public-methods.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/existing-public-methods.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/existing-static-non-public-methods.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/existing-static-non-public-methods.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/existing-static-public-methods.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/existing-static-public-methods.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/extended-non-existing-method-with-trampoline.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/extended-non-existing-method-with-trampoline.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/extended-non-existing-method-with-trampoline2.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/extended-non-existing-method-with-trampoline2.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/method-throws-exception.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/method-throws-exception.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/non-existing-method-with-both-trampoline.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/non-existing-method-with-both-trampoline.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/non-existing-method-with-static-trampoline.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/non-existing-method-with-static-trampoline.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/non-existing-method-with-trampoline.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/non-existing-method-with-trampoline.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/non-existing-methods.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/non-existing-methods.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/shadowing-private-method-with-trampoline.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/shadowing-private-method-with-trampoline.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_call_method_if_exists/shadowing-private-method.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_call_method_if_exists/shadowing-private-method.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_forbid_dynamic_call.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_forbid_dynamic_call.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_ini_str_validator_basic.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_ini_str_validator_basic.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_ini_str_validator_return_from_func.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_ini_str_validator_return_from_func.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_internal_class_prop_intersection.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_internal_class_prop_intersection.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_legacy_iterable.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_legacy_iterable.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_mm_custom_handlers_alloc_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_mm_custom_handlers_alloc_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_mm_custom_handlers_free_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_mm_custom_handlers_free_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_mm_custom_handlers_gc_01.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_mm_custom_handlers_gc_01.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_object_init_with_constructor.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_object_init_with_constructor.phpt) | `zend_test` | missing-capability | missing-capability | missing-capability |
| [tests/zend_object_init_with_constructor_array.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_object_init_with_constructor_array.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_object_init_with_constructor_classes_without_constructor.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_object_init_with_constructor_classes_without_constructor.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_test_compile_string.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_test_compile_string.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_test_handle_post_data.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_test_handle_post_data.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zend_weakmap.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zend_weakmap.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [tests/zstr_init_literal.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zend_test/tests/zstr_init_literal.phpt) | `zend_test` | pass | missing-capability | missing-capability |

## ext/zip (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/oo_addfromstring_reopen_memory.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zip/tests/oo_addfromstring_reopen_memory.phpt) | `memory_get_usage` | missing-capability | missing-capability | pass |

## ext/zlib (2)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/oom_deflate_add.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zlib/tests/oom_deflate_add.phpt) | `memory_get_usage` | pass | pass | missing-capability |
| [tests/oom_gzcompress.phpt](https://github.com/php/php-src/blob/php-8.6.1/ext/zlib/tests/oom_gzcompress.phpt) | `memory_get_usage` | pass | pass | missing-capability |

## sapi/fpm (4)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/gh16628.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/fpm/tests/gh16628.phpt) | `zend_test` | skip | missing-capability | missing-capability |
| [tests/gh8646.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/fpm/tests/gh8646.phpt) | `zend_test` | skip | missing-capability | missing-capability |
| [tests/request_parse_body_multipart.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/fpm/tests/request_parse_body_multipart.phpt) | `zend_test` | skip | missing-capability | missing-capability |
| [tests/request_parse_body_urlencoded.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/fpm/tests/request_parse_body_urlencoded.phpt) | `zend_test` | skip | missing-capability | missing-capability |

## sapi/phpdbg (16)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [tests/clean_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/clean_001.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/clear_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/clear_001.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/finish_leave_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/finish_leave_001.phpt) | `opcache.optimization_level=0` | unsupported | unsupported | unsupported |
| [tests/gh12675.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/gh12675.phpt) | `opcache.enable=0` | unsupported | unsupported | unsupported |
| [tests/gh22480_2.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/gh22480_2.phpt) | `opcache.optimization_level=0` | unsupported | unsupported | unsupported |
| [tests/match_breakpoints_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/match_breakpoints_001.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/match_breakpoints_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/match_breakpoints_002.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/match_breakpoints_003.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/match_breakpoints_003.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/match_breakpoints_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/match_breakpoints_004.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/phpdbg_oplog_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/phpdbg_oplog_001.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/print_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/print_001.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/print_002.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/print_002.phpt) | `opcache.enable_cli=0` | unsupported | unsupported | unsupported |
| [tests/stepping_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/stepping_001.phpt) | `opcache.enable=0` | unsupported | unsupported | unsupported |
| [tests/watch_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/watch_001.phpt) | `opcache.optimization_level=0` | unsupported | unsupported | unsupported |
| [tests/watch_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/watch_004.phpt) | `opcache.optimization_level=0` | unsupported | unsupported | unsupported |
| [tests/watch_007.phpt](https://github.com/php/php-src/blob/php-8.6.1/sapi/phpdbg/tests/watch_007.phpt) | `opcache.optimization_level=0` | unsupported | unsupported | unsupported |

## tests/basic (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [GHSA-2cv3-554h-jpmh_multipart.phpt](https://github.com/php/php-src/blob/php-8.6.1/tests/basic/GHSA-2cv3-554h-jpmh_multipart.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [GHSA-2cv3-554h-jpmh_urlencoded.phpt](https://github.com/php/php-src/blob/php-8.6.1/tests/basic/GHSA-2cv3-554h-jpmh_urlencoded.phpt) | `zend_test` | pass | missing-capability | missing-capability |
| [bug80384.phpt](https://github.com/php/php-src/blob/php-8.6.1/tests/basic/bug80384.phpt) | `memory_get_usage` | pass | pass | fail |

## tests/classes (1)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [constants_comments_001.phpt](https://github.com/php/php-src/blob/php-8.6.1/tests/classes/constants_comments_001.phpt) | `opcache.save_comments=1` | pass | pass | fail |

## tests/output (3)

| Test | Matched | zend | zphp | php-rust |
|---|---|---|---|---|
| [ob_017.phpt](https://github.com/php/php-src/blob/php-8.6.1/tests/output/ob_017.phpt) | `opcache.optimization_level=0` | pass | pass | fail |
| [ob_start_basic_004.phpt](https://github.com/php/php-src/blob/php-8.6.1/tests/output/ob_start_basic_004.phpt) | `opcache.optimization_level=0` | pass | pass | pass |
| [oom_in_internal_output_handler.phpt](https://github.com/php/php-src/blob/php-8.6.1/tests/output/oom_in_internal_output_handler.phpt) | `memory_get_usage` | pass | fail | pass |
