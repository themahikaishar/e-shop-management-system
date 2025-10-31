export const SIDEBAR_ITEMS = [
    {
        name: "Home",
        hrefs: ["/"],
        items: []
    },
    {
        name: "Products",
        herfs: ["/products", "/prints", "/categories", "/brands"],
        items: [
            { name: "List Products", href: "/products", },
            { name: "Add Product", href: "/products/add" },
            { name: "Edit Product", href: "/products/edit" },

            { name: "Print Label", href: "/print-label" },

            { name: "List Categories", href: "/categories" },
            { name: "Add Category", href: "/categories/add" },

            { name: "List Brands", href: "/brands" },
            { name: "Add Brand", href: "/brands/add" },
        ]
    },
    {
        name: "Purchases",
        href: ["/purchases", "/suppliers"],
        items: [
            { name: "List Purchases", href: "/purchases", },
            { name: "Add Purchase", href: "/purchases/add" },

            { name: "List Suppliers", href: "/suppliers" },
            { name: "Add Supplier", href: "/suppliers/add" },
        ]
    },
    {
        name: "Sells",
        href: ["/sells", "/sell-returns"],
        items: [
            { name: "List Sells", href: "/sells", },

            { name: "List Returns", href: "/sell-returns", },
            { name: "Add Return", href: "/sell-returns/add", },
        ]
    },
    {
        name: "Stocks Adjust",
        href: ["/stocks"],
        items: [
            { name: "List Stocks", href: "/stocks", },
            { name: "Add Stock", href: "/stocks/add", },
        ]
    },
    {
        name: "Reports",
        href: ["/reports"],
        items: [
            { name: "Sell Reports", href: "/report/sell", },
            { name: "Product Reports", href: "/report/product", },
            { name: "Category Reports", href: "/report/category", },
            { name: "Brand Reports", href: "/report/brand", },
            { name: "Supplier Reports", href: "/report/supplier", },
        ]
    },
    {
        name: "Settings",
        href: ["/settings"],
        items: []
    },
]