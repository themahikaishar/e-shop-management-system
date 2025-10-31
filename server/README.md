### Routes

#### Owners

- create_owner(POST, "/admin/owners")
  - cookies({ token })
  - payload({ name, domain })
  - reply({ id })

- get_owner(GET, "/owners")
  - cookies({ token, owner_id })
  - reply({ name, domain })

#### businesses

- create_bussiness(POST, "/admin/businesses")
  - cookies({ token, owner_id })
  - payload({ name })
  - reply({ id })

- get_all_businesses(GET, "/businesses")
  - cookies({ token, owner_id })
  - reply({ id, name }[])

- get_business(GET, "/businesses/:business_id")
  - cookies({ token })
  - params({ business_id })
  - reply({ id, name })

#### users

- create_user(POST, "/admin/users")
  - cookies({ token, owner_id })
  - payload({ name, email, password })
  - reply({ id })

- get_all_users(GET, "/users")
  - cookies({ token, owner_id })
  - reply({ role, name })

- get_user(GET, "/users/:user_id")
  - cookies({ token })
  - params({ user_id })
  - reply({ role, name })

#### categories

- create_category(POST, "/categories")
  - cookies({ token, owner_id })
  - payload({ name, parent_id? })
  - reply({ id })

- get_all_categories(GET, "/categories")
  - cookies({ token, owner_id })
  - reply({ id, name, parent_id? }[])

- get_all_sub_categories(GET, "/categories/sub/:category_id)
  - cookies({ token })
  - params({ category_id })
  - reply({ id, name, parent_id? }[])


#### brands

- create_brand(POST, "/brands")
  - cookies({ token, owner_id })
  - payload({ name })
  - reply({ id })

- get_all_brands(GET, "/brands")
  - cookies({ token, owner_id })
  - reply({ id, name }[])


#### products

- create_product(POST, "/products")
  - cookies({ token, owner_id })
  - payload({ name, barcode, price, category_id, brand_id, is_for_sell, is_disabled })
  - reply({ id })

- get_all_products(GET, "/products")
  - cookies({ token, owner_id })
  - reply({ id, name, barcode, price, category }[])

- get_product(GET, "/products/one/:product_id")
  - cookies({ token })
  - params({ product_id })
  - reply({ id, name, barcode, price, category })


#### suppliers

- create_supplier(POST, "/suppliers")
  - cookies({ token, owner_id }) 
  - payload({ name, phone?, email?, location? })
  - reply({ id })

- get_all_suppliers(GET, "/suppliers")
  - cookies({ token, owner_id })
  - reply({ id, name, phone?, email?, location? }[])

#### purchases

- create_purchase(POST, "/purchases")
  - cookies({ token, owner_id })
  - payload({ 
    purchase: { supplier_id },
    products: { product_id, buying_price, quantity }[]
  })
  - reply({ id })

- get_all_purchases(GET, "/purchases)
  - cookies({ token, owner_id })
  - reply({ id, supplier_id, supplier, created_at }[])

- get_purchase(GET, "/purchases/one/:purhcase_id")
  - cookies({ token })
  - params({ purhcase_id })
  - reply({
    purchase: { id, supplier_id, supplier, created_at },
    products: { id, name, barcode, price, buying_price, quantity }[]
  })

#### sells

- create_sell(POST, "/sells")
  - cookies({ token, owner_id })
  - payload({ 
    sell: { fixed, discount },
    products: { product_id, quantity, fixed, discount }[]
  })
  - reply({ id })

- get_all_sells(GET, "/sells)
  - cookies({ token, owner_id })
  - reply({ id, fixed, discount, created_at }[])

- get_sell(GET, "/sells/one/:sell_id")
  - cookies({ token })
  - params({ sell_id })
  - reply({
    sell: { id, fixed, discount, created_at },
    products: { name, barcode, price, id, product_id, quantity, fixed, discount }[]
  })