#!/usr/bin/env bash

# placeholder for checking completion condition
# e.g. curl ...


function check() {
    exit 0 # if condition is met
    # some other condition - exit 1,2, etc
}


case "$1" in
    *)
        check
        ;;
esac