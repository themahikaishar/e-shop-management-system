import { Id } from "@/types/database";
import { ICreateReply, IReply, server } from "./app";

export interface IPurchaseCreatePayload {
  supplier_id: Id
}

export interface IPurchasedProductCreatePayload {
  product_id: Id,
  buying_price: number,
  quantity: number
}

export interface IPurchaseCreateHandlerPayload {
  purchase: IPurchaseCreatePayload,
  products: IPurchasedProductCreatePayload[],
}

export interface IPurchaseReply {
  id: Id,
  supplier_id: Id,
  supplier: string,
  created_at: Date,
}

export interface IPurchasedProductReply {
  id: Id,
  name: string,
  barcode: string,
  price: number,

  buying_price: number,
  quantity: number;
}

export interface IPurchasedProductHandlerReply {
  purchase: IPurchaseReply,
  products: IPurchasedProductReply[]
}

export async function create_purchase_api(payload: IPurchaseCreateHandlerPayload, token: string) {
  return await server.post(`/`)
    .header("token", token)
    .body(payload)
    .execute<IReply<ICreateReply>>()
}

export async function get_all_purchases_api(token: string) {
  return await server.get("/")
    .header("token", token)
    .execute<IReply<IPurchaseReply[]>>()
}

export async function get_purchased_products_api(purchase_id: Id, token: string) {
  return await server.get(`/${purchase_id}`)
    .header("token", token)
    .execute<IReply<IPurchasedProductHandlerReply>>()
}