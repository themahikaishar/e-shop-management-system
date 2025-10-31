import { Id } from "@/types/database";
import { ICreateReply, IReply, server } from "./app";

export interface ISellCreatePayload {
  fixed: number,
  discount: number
}

export interface ISoldProductCreatePayload {
  product_id: Id,
  quantity: number,
  fixed: number,
  discount: number,
}

export interface ISellCreateHandlerPayload {
  sell: ISellCreatePayload,
  products: ISoldProductCreatePayload[],
}

export interface ISellReply {
  id: Id,
  fixed: number,
  discount: number,
  created_at: Date,
}

export interface ISoldProductReply {
  name: string,
  barcode: string,
  price: string,
  
  id: Id;
  product_id: Id,
  quantity: number,
  fixed: number,
  discount: number,
}

export interface ISoldProductHandlerReply {
  sell: ISellReply,
  products: ISoldProductReply[]
}

export async function create_sell_api(payload: ISellCreateHandlerPayload, token: string) {
  return await server.post(`/`)
    .header("token", token)
    .body(payload)
    .execute<IReply<ICreateReply>>()
}

export async function get_all_sells_api(token: string) {
  return await server.get("/")
    .header("token", token)
    .execute<IReply<ISellReply[]>>()
}

export async function get_sold_products_api(sell_id: Id, token: string) {
  return await server.get(`/${sell_id}`)
    .header("token", token)
    .execute<IReply<ISoldProductHandlerReply>>()
}