import { Sidebar } from "@/components/common";
import { DataTable } from "@/components/ui";

export default function HomePage() {
  return (
    <>
      <div className="flex">
        <Sidebar />
        <main className="flex-grow bg-purple-900">
          <h1>Main</h1>

          <DataTable.Table
            name="DataTable Preview"
            descrbiton="DataTable Preview Describtion"
            head={["Id", "Name", "Options"]}
            data={[
              {
                name: "A",
                id: "B",
              },
            ]}
            renderItem={(item) => (
              <DataTable.Row key={item.id}>
                <DataTable.Col key={""}>{item.id}</DataTable.Col>
                <DataTable.Col key={""}>{item.name}</DataTable.Col>
              </DataTable.Row>
            )}
          />
        </main>
      </div>
    </>
  );
}
