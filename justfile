set default-list := true
set positional-arguments

run day problem input_file:
    rustc day_{{day}}/problem_{{problem}}/solution.rs -o day_{{day}}/problem_{{problem}}/solution
    cd day_{{day}}/problem_{{problem}} && ./solution {{input_file}}
