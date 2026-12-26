set default-list := true
set positional-arguments

run day problem input_file:
    cd day_{{day}}/problem_{{problem}} && cargo run {{input_file}}
