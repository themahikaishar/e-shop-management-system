import { Id } from "@/types/database";
import { ICreateReply, IReply, server } from "./app";

export interface IBrandCreatePayload {
  name: string;
}

export interface IBrandReply {
  id: Id;
  name: string;
}

export async function create_brand_api(payload: IBrandCreatePayload, token: string) {
  return await server.post(`/`).header("token", token).body(payload).execute<IReply<ICreateReply>>();
}

export async function get_all_brands_api(token: string) {
  return await server.get("/").header("token", token).execute<IBrandReply[]>();
}
