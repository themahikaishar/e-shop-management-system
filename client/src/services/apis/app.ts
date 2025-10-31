import { Id } from "@/types/database"
import { Fetcher } from "@/utils"

export interface IReply<T> {
  success: boolean,
  data: T
}

export interface ICreateReply {
  id: Id,
}

export const server = new Fetcher("http://localhost:8080");

