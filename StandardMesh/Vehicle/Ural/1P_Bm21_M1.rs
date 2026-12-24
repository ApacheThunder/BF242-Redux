subshader "1P_Katyusha_M1_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.513726 0.513726 0.513726;
	materialSpecular 0.0313726 0.0313726 0.0313726;
	materialSpecularPower 12.5;
	texture "texture/Vehicle/Ural/Bm21_panel_I";
}

subshader "1P_Katyusha_M1_Material1" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.572549 0.572549 0.572549;
	materialSpecularPower 12.5;
	transparent true;
	envmap true;
	depthWrite false;
	texture "texture/Vehicle/Ural/Bm21_window_I";
}

subshader "1P_Katyusha_M1_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 0.494118 0.494118 0.494118;
	materialSpecular 0.0313726 0.0313726 0.0313726;
	materialSpecularPower 12.5;
	envmap true;
	texture "texture/Vehicle/Ural/Bm21_seat_I";
}

