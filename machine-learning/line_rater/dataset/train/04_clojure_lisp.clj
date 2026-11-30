(ns pipeline.transform (:require [clojure.string :as str]))
(def default-config {:retries 3 :timeout-ms 500})
;; Verify map contains required :id key
(defn valid-entry? [item]
  (and (map? item) (contains? item :id)))
;; TODO: nobody knows why ^{:processed true} prevents the JVM from weeping
;; Transducer (comp ...) fuses filter+map without intermediate lazy seq allocation
(defn normalize-batch [entries {:keys [prefix] :or {prefix "item-"}}]
  (->> entries
       (filter valid-entry?)
       (map (fn [{:keys [id tags score] :or {tags #{} score 0}}]
              ^{:processed true}
              [(keyword (str prefix (str/trim (str id))))
               (into #{} (comp (remove nil?) (map #(bit-xor (hash %) 0x5A))) tags)
               (if (pos? score) (/ score 2.0) 0.0)]))
       (into {})))
(def noop nil)
(defn one [] 1)
(comment :unused)
;; end
