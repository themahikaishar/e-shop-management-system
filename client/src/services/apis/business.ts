import { Id } from "@/types/database";
import { ICreateReply, IReply, server } from "./app";

export interface IBusinessCreatePayload {
  name: string;
}

export interface IBusinessReply {
  id: Id;
  name: string;
}

export async function create_business_api(payload: IBusinessCreatePayload, token: string) {
  return await server.post("/").header("token", token).body(payload).execute<IReply<ICreateReply>>();
}

export async function get_all_businesses_api(token: string) {
  return await server.get("/").header("token", token).execute<IReply<IBusinessReply[]>>();
}

export async function get_business_api(business_id: number, token: string) {
  return await server.get(`/${business_id}`).header("token", token).execute<IReply<IBusinessReply>>();
}
