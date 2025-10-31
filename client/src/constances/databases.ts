export const BUSSINESSES = {
    id: 1,
    name: "City Cart",
}

export const USERS = [
    {
        id: 1,
        role: "UserRoles.Employee",
        name: "Koishor",
        email: "koishor@gmail.com",
        password: "koishor",
        created_at: new Date(),
    }
];

export const CATEGORIES = [
    { 
        id: 1,
        name: "Food",
        created_at: new Date(),
    }
]

export const BRANDS = [
    {
        id: 1,
        name: "Uniliver",
        created_at: new Date(),
    }
]

export const SUPPLIERS = [
    {
        id: 1,
        name: "Uniliver",
        phone: "phone number",
        created_at: new Date(),
    }
]

export const PRODUCTS = [
    {
        id: 1,
        name: "Cadbery Slik",
        category_id: 1,
        brand_id: 1,
        price: 200,
        is_for_sell: true,
        is_disabled: false,
        created_at: new Date(),
        updated_at: new Date(),
    }
]

export const PURCHASES = [
    {
        id: 1,
        supplier_id: 1,
        created_at: new Date(),
        updated_at: new Date(),
    }
]

export const PURCHASED_PRODUCTS = [
    {
        id: 1,
        purchase_id: 1,
        product_id: 1,
        qunatity: 5,
        buying_price: 120,
        created_at: new Date(),
        updated_at: new Date(),
    }
]