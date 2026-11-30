;; List and continuation utilities for stream filtering
;; No external dependencies required

(define *default-batch-size* 32)
(define *empty-marker* '())

(define (make-counter start)
  (let ((n start))
    (lambda ()
      (set! n (+ n 1))
      n)))

(define (identity x) x)
(define (constantly x) (lambda (_) x))

(define (find-first pred lst)
  (call/cc
    (lambda (return)
      (for-each
        (lambda (item)
          (when (pred item)
            (return item)))
        lst)
      #f)))

(define (partition-by pred lst)
  (let loop ((rest lst) (yes '()) (no '()))
    (cond
      ((null? rest) (cons (reverse yes) (reverse no)))
      ((pred (car rest)) (loop (cdr rest) (cons (car rest) yes) no))
      (else (loop (cdr rest) yes (cons (car rest) no))))))

(define (drop-prefix n lst)
  (if (or (<= n 0) (null? lst))
      lst
      (drop-prefix (- n 1) (cdr lst))))
