## Business rule: apples and liters

* `apples_kg` does not strictly limit liters sold.
* Selling juice without apples is valid.
* Total liters sold may be greater than the liters implied by `apples_kg`.
* Do not enforce a hard apples-to-liters constraint unless explicitly required by the current feature.
* Apples may still affect pricing, allocation, credit, or reporting logic even when they do not limit liters sold.