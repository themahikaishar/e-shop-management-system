import React from 'react'
import Link from 'next/link';
import { SIDEBAR_ITEMS } from "../../../constances";


export default function Sidebar() {
    return (
        <div className="max-w-[15rem] bg-purple-900 scroll-y">
            {/* Sidebar Head */}
            <div className="">

            </div>

            {/* Sidebar Content */}
            <div className="flex flex-col gap-2">
                {SIDEBAR_ITEMS.map(item => (
                    <div className="" key={item.name}>
                        <Link className="px-4 py-4 flex bg-purple-800 text-sm font-semibold" href="/">
                            <span>{item.name}</span>
                        </Link>

                        <div className="pl-2">
                            {item.items.map(menu_item => (
                                <Link className="px-4 py-2 flex bg-black/10 text-sm font-semibold hover:bg-black/20" href={menu_item.href} key={menu_item.name}>
                                    <span>{menu_item.name}</span>
                                </Link>
                            ))}
                        </div>
                    </div>
                ))}
            </div>
        </div>
    )
}
