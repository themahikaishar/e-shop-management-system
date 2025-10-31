import { Id } from "@/types/database";
import { ICreateReply, IReply, server } from "./app";

export interface ICategoryCreatePayload {
  name: string;
  parent_id?: Id;
}

export interface ICategoryReply {
  id: Id;
  name: string;
}

export async function create_category_api(payload: ICategoryCreatePayload, token: string) {
  return await server.post(`/`).header("token", token).body(payload).execute<IReply<ICreateReply>>();
}

export async function get_all_categories_api(skip: number, limit: number, token: string) {
  return await server.get("/").header("token", token).execute<IReply<ICategoryReply[]>>();
}

export async function get_all_sub_categories_api(parent_id: string, skip: number, limit: number, token: string) {
  return await server.get(`/${parent_id}`).header("token", token).execute<IReply<ICategoryReply[]>>();
}
