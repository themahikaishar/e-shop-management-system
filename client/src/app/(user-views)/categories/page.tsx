import { DataTable } from "@/components/ui";
import { NextPageProps } from "@/libs/nextjs";

export default function GetAllCategoriesPage({ }: NextPageProps<{ skip?: number, limit?: number }>) {
  return (
    <section className="">

      <DataTable.Table descrbiton="All Categories" head={["Id", "Name", "Options"]} data={[]} renderItem={(item) => (
        <DataTable.Row key={item.id}>
          <DataTable.Col key="id">{item.id}</DataTable.Col>
          <DataTable.Col key="name">{item.name}</DataTable.Col>
          <DataTable.Col key="options"><div className="full"></div></DataTable.Col>
        </DataTable.Row>
      )} />
    </section>
  )
}