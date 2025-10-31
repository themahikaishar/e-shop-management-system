import { Id } from "@/types/database";
import { ICreateReply, IReply, server } from "./app";

export interface IProductCreatePayload {
  name: string;
  barcode?: string,
  price?: number,
  category_id?: Id,
  brand_id?: Id,
  is_for_sell: Boolean,
  is_disabled: Boolean,
}

export interface IProductReply {
  id: Id;
  name: string;
  barcode?: string,
  price: number,
  category?: string,
}

export async function create_product_api(payload: IProductCreatePayload, token: string) {
  return await server.post("/").header("token", token).body(payload).execute<IReply<ICreateReply>>();
}

export async function get_all_products_api(token: string) {
  return await server.get("/").header("token", token).execute<IReply<IProductReply[]>>();
}

export async function get_product_api(product_id: number, token: string) {
  return await server.get(`/${product_id}`).header("token", token).execute<IReply<IProductReply>>();
}
