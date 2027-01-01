*> Given the independent Basset rows in tests/data/x34.tsv, when the array CALL runs,
*> then each result agrees, invalid lengths keep the output, and null pointers report errors.
identification division.
program-id. basset-replay.
environment division.
input-output section.
file-control.
    select reference-data assign to "tests/data/x34.tsv"
        organization line sequential.
data division.
file section.
fd reference-data.
01 reference-row pic x(2000).
working-storage section.
copy RMSTATUS.
copy RMDETAIL.
copy RMBASSET.
01 eof-flag binary-char value 0.
01 row-name pic x(80).
01 arguments-text pic x(1000).
01 expected-text pic x(80).
01 argument-table.
   05 argument-text pic x(80) occurs 16 times.
01 samples.
   05 velocity usage comp-2 occurs 12 times.
01 sample-count usage binary-double unsigned.
01 time-step usage comp-2.
01 diameter usage comp-2.
01 density usage comp-2.
01 viscosity usage comp-2.
01 result-value usage comp-2.
01 expected-value usage comp-2.
01 status-code usage binary-long.
01 index-value usage binary-long.
01 rows-checked usage binary-long value 0.
01 null-pointer usage pointer.
procedure division.
main-paragraph.
    open input reference-data
    perform until eof-flag = 1
        read reference-data
            at end move 1 to eof-flag
            not at end perform replay-row
        end-read
    end-perform
    close reference-data
    if rows-checked not = 3
        display "FAIL Basset reference row count " rows-checked
        move 1 to return-code
        stop run
    end-if
    perform error-cases
    display "COBOL BASSET OK: " rows-checked " reference rows"
    stop run.
replay-row.
    move spaces to row-name arguments-text expected-text
    unstring reference-row delimited by x"09"
        into row-name arguments-text expected-text
    end-unstring
    if row-name not = "basset" exit paragraph end-if
    move spaces to argument-table
    unstring arguments-text delimited by ","
        into argument-text(1) argument-text(2) argument-text(3) argument-text(4)
             argument-text(5) argument-text(6) argument-text(7) argument-text(8)
             argument-text(9) argument-text(10) argument-text(11) argument-text(12)
             argument-text(13) argument-text(14) argument-text(15) argument-text(16)
    end-unstring
    compute time-step = function numval-f(argument-text(1))
    compute diameter = function numval-f(argument-text(2))
    compute density = function numval-f(argument-text(3))
    compute viscosity = function numval-f(argument-text(4))
    move 0 to sample-count
    perform varying index-value from 5 by 1 until index-value > 16
        or argument-text(index-value) = spaces
        add 1 to sample-count
        compute velocity(sample-count) = function numval-f(argument-text(index-value))
    end-perform
    compute expected-value = function numval-f(expected-text)
    call RM-BASSET-HISTORY-FORCE
        using by reference samples by value sample-count
              by value time-step by value diameter by value density by value viscosity
              by reference result-value by reference RM-ERROR-DETAIL
        returning status-code
    if status-code not = RM-STATUS-OK
        display "FAIL Basset status " status-code
        move 1 to return-code
        stop run
    end-if
    if function abs(result-value - expected-value) > function abs(expected-value) * 1.0E-13
        display "FAIL Basset reference result " result-value " expected " expected-value
        move 1 to return-code
        stop run
    end-if
    add 1 to rows-checked.
error-cases.
    set null-pointer to null
    move 0 to sample-count
    move 123 to result-value
    call RM-BASSET-HISTORY-FORCE
        using by reference samples by value sample-count
              by value time-step by value diameter by value density by value viscosity
              by reference result-value by reference RM-ERROR-DETAIL
        returning status-code
    if function mod(status-code, 256) not = RM-STATUS-INVALID-INPUT or result-value not = 123
        display "FAIL Basset empty history"
        move 1 to return-code
        stop run
    end-if
    move 2 to sample-count
    call RM-BASSET-HISTORY-FORCE
        using by value null-pointer by value sample-count
              by value time-step by value diameter by value density by value viscosity
              by reference result-value by reference RM-ERROR-DETAIL
        returning status-code
    if function mod(status-code, 256) not = RM-STATUS-NULL-POINTER or result-value not = 123
        display "FAIL Basset null history"
        move 1 to return-code
        stop run
    end-if
    call RM-BASSET-HISTORY-FORCE
        using by reference samples by value sample-count
              by value time-step by value diameter by value density by value viscosity
              by value null-pointer by value null-pointer
        returning status-code
    if function mod(status-code, 256) not = RM-STATUS-NULL-POINTER
        display "FAIL Basset null output"
        move 1 to return-code
        stop run
    end-if.
